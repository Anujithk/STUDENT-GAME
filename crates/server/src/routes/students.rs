use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::{get, post},
};
use axum_extra::extract::cookie::CookieJar;
use sba_shared::{
    AuthSessionResponse, BranchOption, HealthResponse, LeaderboardEntry, RegisterStudentRequest,
    RegistrationOptionsResponse, SemesterOption, StudentAccessRequest, StudentProfile,
    UpdateProfileRequest, validate_full_name, validate_indian_phone, validate_semester_code,
};
use serde::Deserialize;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    AppState,
    auth::{
        STUDENT_SESSION_COOKIE, StudentRow, authenticate_student, build_session_cookie,
        clear_session_cookie, issue_student_session,
    },
    error::AppError,
};

pub fn student_routes() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(health_check))
        .route("/api/meta/options", get(registration_options))
        .route("/api/students/register", post(register_student))
        .route("/api/students/access", post(access_student))
        .route("/api/students/logout", post(logout_student))
        .route("/api/students/me", get(get_me).patch(update_me))
        .route("/api/leaderboard/preview", get(leaderboard_preview))
}

async fn health_check(State(state): State<AppState>) -> Result<Json<HealthResponse>, AppError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await?;

    Ok(Json(HealthResponse {
        status: "ok".to_string(),
        database: "connected".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}

#[derive(FromRow)]
struct BranchDb {
    id: Uuid,
    code: String,
    name: String,
    is_active: bool,
}

#[derive(FromRow)]
struct SemesterDb {
    id: Uuid,
    code: String,
    label: String,
    sort_order: i32,
    is_active: bool,
}

async fn registration_options(
    State(state): State<AppState>,
) -> Result<Json<RegistrationOptionsResponse>, AppError> {
    let branches = sqlx::query_as::<_, BranchDb>(
        r#"
        SELECT id, code, name, is_active
        FROM branches
        WHERE is_active = TRUE
        ORDER BY name ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|b| BranchOption {
        id: b.id,
        code: b.code,
        name: b.name,
        is_active: b.is_active,
    })
    .collect();

    let semesters = sqlx::query_as::<_, SemesterDb>(
        r#"
        SELECT id, code, label, sort_order, is_active
        FROM semesters
        WHERE is_active = TRUE
        ORDER BY sort_order ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|s| SemesterOption {
        id: s.id,
        code: s.code,
        label: s.label,
        sort_order: s.sort_order,
        is_active: s.is_active,
    })
    .collect();

    Ok(Json(RegistrationOptionsResponse {
        branches,
        semesters,
    }))
}

async fn verify_active_branch_and_semester(
    pool: &PgPool,
    branch_id: Uuid,
    semester_code: &str,
) -> Result<(), AppError> {
    let branch_active = sqlx::query_scalar::<_, bool>(
        "SELECT is_active FROM branches WHERE id = $1",
    )
    .bind(branch_id)
    .fetch_optional(pool)
    .await?;

    if branch_active != Some(true) {
        return Err(AppError::bad_request(
            "Selected branch is unavailable or disabled.",
        ));
    }

    let semester_active = sqlx::query_scalar::<_, bool>(
        "SELECT is_active FROM semesters WHERE code = $1",
    )
    .bind(semester_code)
    .fetch_optional(pool)
    .await?;

    if semester_active != Some(true) {
        return Err(AppError::bad_request(
            "Selected semester is unavailable or disabled.",
        ));
    }

    Ok(())
}

async fn fetch_student_rank(pool: &PgPool, student_id: Uuid) -> Result<Option<i64>, AppError> {
    let rank = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT rank FROM (
            SELECT id, RANK() OVER (ORDER BY total_score DESC, total_kills DESC, created_at ASC) AS rank
            FROM students
            WHERE account_status = 'ACTIVE'
        ) ranked
        WHERE id = $1
        "#,
    )
    .bind(student_id)
    .fetch_optional(pool)
    .await?;

    Ok(rank)
}

async fn register_student(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<RegisterStudentRequest>,
) -> Result<(StatusCode, CookieJar, Json<AuthSessionResponse>), AppError> {
    let full_name = validate_full_name(&payload.full_name).map_err(AppError::bad_request)?;
    let phone_number =
        validate_indian_phone(&payload.phone_number).map_err(AppError::bad_request)?;
    let semester = validate_semester_code(&payload.semester).map_err(AppError::bad_request)?;

    verify_active_branch_and_semester(&state.pool, payload.branch_id, &semester).await?;

    let existing_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM students WHERE phone_number = $1",
    )
    .bind(&phone_number)
    .fetch_optional(&state.pool)
    .await?;

    if existing_id.is_some() {
        return Err(AppError::conflict(
            "This phone number is already registered. Use Returning Student Access with your matching details.",
        ));
    }

    let inserted_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        INSERT INTO students (full_name, phone_number, semester_code, branch_id)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
    )
    .bind(&full_name)
    .bind(&phone_number)
    .bind(&semester)
    .bind(payload.branch_id)
    .fetch_one(&state.pool)
    .await?;

    let student = fetch_student_by_id(&state.pool, inserted_id).await?;
    let rank = fetch_student_rank(&state.pool, inserted_id).await?;
    let (raw_token, expires_at) =
        issue_student_session(&state.pool, inserted_id, state.config.session_ttl_hours).await?;

    let cookie = build_session_cookie(
        STUDENT_SESSION_COOKIE,
        raw_token,
        state.config.session_ttl_hours,
        state.config.cookie_secure,
    );

    Ok((
        StatusCode::CREATED,
        jar.add(cookie),
        Json(AuthSessionResponse {
            student: student.into_profile(rank),
            expires_at,
        }),
    ))
}

async fn access_student(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<StudentAccessRequest>,
) -> Result<(CookieJar, Json<AuthSessionResponse>), AppError> {
    let full_name = validate_full_name(&payload.full_name).map_err(AppError::bad_request)?;
    let phone_number =
        validate_indian_phone(&payload.phone_number).map_err(AppError::bad_request)?;
    let semester = validate_semester_code(&payload.semester).map_err(AppError::bad_request)?;

    let student = sqlx::query_as::<_, StudentRow>(
        r#"
        SELECT
            s.id, s.full_name, s.phone_number, s.semester_code, s.branch_id,
            b.code AS branch_code, b.name AS branch_name,
            s.account_status, s.total_score, s.total_matches, s.total_kills,
            s.total_deaths, s.total_assists, s.total_wins, s.highest_score,
            s.created_at
        FROM students s
        INNER JOIN branches b ON b.id = s.branch_id
        WHERE s.phone_number = $1
        "#,
    )
    .bind(&phone_number)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| {
        AppError::not_found(
            "No student profile matches that phone number. Please register first.",
        )
    })?;

    if student.account_status == "BLOCKED" {
        return Err(AppError::forbidden(
            "Your student account has been blocked by an administrator.",
        ));
    }

    let details_match = student.full_name.eq_ignore_ascii_case(&full_name)
        && student.semester_code == semester
        && student.branch_id == payload.branch_id;

    if !details_match {
        return Err(AppError::unauthorized(
            "Student details do not match the registered profile for this phone number.",
        ));
    }

    let rank = fetch_student_rank(&state.pool, student.id).await?;
    let (raw_token, expires_at) =
        issue_student_session(&state.pool, student.id, state.config.session_ttl_hours).await?;

    let cookie = build_session_cookie(
        STUDENT_SESSION_COOKIE,
        raw_token,
        state.config.session_ttl_hours,
        state.config.cookie_secure,
    );

    Ok((
        jar.add(cookie),
        Json(AuthSessionResponse {
            student: student.into_profile(rank),
            expires_at,
        }),
    ))
}

async fn logout_student(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    if let Some(cookie) = jar.get(STUDENT_SESSION_COOKIE) {
        let token_hash = crate::auth::hash_token(cookie.value());
        sqlx::query("UPDATE game_sessions SET revoked_at = NOW() WHERE token_hash = $1 AND revoked_at IS NULL")
            .bind(&token_hash)
            .execute(&state.pool)
            .await?;
    }

    Ok((
        jar.add(clear_session_cookie(
            STUDENT_SESSION_COOKIE,
            state.config.cookie_secure,
        )),
        StatusCode::NO_CONTENT,
    ))
}

async fn get_me(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<StudentProfile>, AppError> {
    let (student, _) = authenticate_student(&state.pool, &jar).await?;
    let rank = fetch_student_rank(&state.pool, student.id).await?;
    Ok(Json(student.into_profile(rank)))
}

async fn update_me(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<UpdateProfileRequest>,
) -> Result<Json<StudentProfile>, AppError> {
    let (student, _) = authenticate_student(&state.pool, &jar).await?;
    let full_name = validate_full_name(&payload.full_name).map_err(AppError::bad_request)?;
    let semester = validate_semester_code(&payload.semester).map_err(AppError::bad_request)?;
    verify_active_branch_and_semester(&state.pool, payload.branch_id, &semester).await?;

    sqlx::query(
        r#"
        UPDATE students
        SET full_name = $1, semester_code = $2, branch_id = $3, updated_at = NOW()
        WHERE id = $4
        "#,
    )
    .bind(&full_name)
    .bind(&semester)
    .bind(payload.branch_id)
    .bind(student.id)
    .execute(&state.pool)
    .await?;

    let updated = fetch_student_by_id(&state.pool, student.id).await?;
    let rank = fetch_student_rank(&state.pool, student.id).await?;
    Ok(Json(updated.into_profile(rank)))
}

#[derive(Deserialize)]
pub struct LeaderboardQuery {
    pub limit: Option<i64>,
}

#[derive(FromRow)]
struct LeaderboardDb {
    rank: i64,
    student_id: Uuid,
    full_name: String,
    branch_code: String,
    semester_code: String,
    total_kills: i32,
    total_deaths: i32,
    total_assists: i32,
    total_wins: i32,
    total_score: i64,
}

async fn leaderboard_preview(
    State(state): State<AppState>,
    Query(query): Query<LeaderboardQuery>,
) -> Result<Json<Vec<LeaderboardEntry>>, AppError> {
    let limit = query.limit.unwrap_or(10).clamp(1, 50);

    let rows = sqlx::query_as::<_, LeaderboardDb>(
        r#"
        SELECT
            RANK() OVER (ORDER BY s.total_score DESC, s.total_kills DESC, s.created_at ASC) AS rank,
            s.id AS student_id,
            s.full_name,
            b.code AS branch_code,
            s.semester_code,
            s.total_kills,
            s.total_deaths,
            s.total_assists,
            s.total_wins,
            s.total_score
        FROM students s
        INNER JOIN branches b ON b.id = s.branch_id
        WHERE s.account_status = 'ACTIVE'
        ORDER BY rank ASC
        LIMIT $1
        "#,
    )
    .bind(limit)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| LeaderboardEntry {
                rank: r.rank,
                student_id: r.student_id,
                full_name: r.full_name,
                branch_code: r.branch_code,
                semester: r.semester_code,
                kills: r.total_kills,
                deaths: r.total_deaths,
                assists: r.total_assists,
                wins: r.total_wins,
                score: r.total_score,
            })
            .collect(),
    ))
}

async fn fetch_student_by_id(pool: &PgPool, id: Uuid) -> Result<StudentRow, AppError> {
    sqlx::query_as::<_, StudentRow>(
        r#"
        SELECT
            s.id, s.full_name, s.phone_number, s.semester_code, s.branch_id,
            b.code AS branch_code, b.name AS branch_name,
            s.account_status, s.total_score, s.total_matches, s.total_kills,
            s.total_deaths, s.total_assists, s.total_wins, s.highest_score,
            s.created_at
        FROM students s
        INNER JOIN branches b ON b.id = s.branch_id
        WHERE s.id = $1
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .map_err(AppError::from)
}
