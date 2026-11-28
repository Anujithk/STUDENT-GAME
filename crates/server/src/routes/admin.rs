use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, patch, post},
};
use axum_extra::extract::cookie::CookieJar;
use chrono::{DateTime, Utc};
use sba_shared::{
    AccountStatus, AdminCreateStudentRequest, AdminDashboardOverview, AdminLoginRequest,
    AdminSessionResponse, AdminStudentRecord, AdminUpdateStudentRequest, BranchOption,
    CreateBranchRequest, LeaderboardEntry, SemesterOption, UpdateBranchRequest,
    UpdateSemesterRequest, mask_phone, validate_full_name, validate_indian_phone,
    validate_semester_code,
};
use serde::Deserialize;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    AppState,
    auth::{
        ADMIN_SESSION_COOKIE, authenticate_admin, build_session_cookie, clear_session_cookie,
        hash_token, issue_admin_session, verify_password,
    },
    error::AppError,
};

pub fn admin_routes() -> Router<AppState> {
    Router::new()
        .route("/api/admin/login", post(admin_login))
        .route("/api/admin/logout", post(admin_logout))
        .route("/api/admin/me", get(admin_me))
        .route("/api/admin/dashboard", get(admin_dashboard))
        .route("/api/admin/students", get(list_students).post(create_student))
        .route("/api/admin/students/{id}", patch(update_student))
        .route("/api/admin/branches", get(list_branches).post(create_branch))
        .route("/api/admin/branches/{id}", patch(update_branch))
        .route("/api/admin/semesters", get(list_semesters))
        .route("/api/admin/semesters/{id}", patch(update_semester))
}

#[derive(FromRow)]
struct AdminLoginRow {
    id: Uuid,
    username: String,
    password_hash: String,
    role: String,
    is_active: bool,
}

async fn write_audit_log(
    pool: &PgPool,
    admin_id: Uuid,
    action: &str,
    target_type: &str,
    target_id: Option<Uuid>,
    details: serde_json::Value,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        INSERT INTO admin_audit_logs (admin_id, action, target_type, target_id, details)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(admin_id)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(details)
    .execute(pool)
    .await?;
    Ok(())
}

async fn admin_login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<AdminLoginRequest>,
) -> Result<(CookieJar, Json<AdminSessionResponse>), AppError> {
    let username = payload.username.trim();
    if username.is_empty() || payload.password.is_empty() {
        return Err(AppError::bad_request("Username and password are required."));
    }

    let admin = sqlx::query_as::<_, AdminLoginRow>(
        "SELECT id, username, password_hash, role, is_active FROM admin_users WHERE username = $1",
    )
    .bind(username)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::unauthorized("Invalid administrator credentials."))?;

    if !admin.is_active || !verify_password(&payload.password, &admin.password_hash) {
        return Err(AppError::unauthorized("Invalid administrator credentials."));
    }

    let (raw_token, expires_at) = issue_admin_session(
        &state.pool,
        admin.id,
        state.config.admin_session_ttl_hours,
    )
    .await?;

    let cookie = build_session_cookie(
        ADMIN_SESSION_COOKIE,
        raw_token,
        state.config.admin_session_ttl_hours,
        state.config.cookie_secure,
    );

    Ok((
        jar.add(cookie),
        Json(AdminSessionResponse {
            username: admin.username,
            role: admin.role,
            expires_at,
        }),
    ))
}

async fn admin_logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    if let Some(cookie) = jar.get(ADMIN_SESSION_COOKIE) {
        let token_hash = hash_token(cookie.value());
        sqlx::query(
            "UPDATE admin_sessions SET revoked_at = NOW() WHERE token_hash = $1 AND revoked_at IS NULL",
        )
        .bind(&token_hash)
        .execute(&state.pool)
        .await?;
    }

    Ok((
        jar.add(clear_session_cookie(
            ADMIN_SESSION_COOKIE,
            state.config.cookie_secure,
        )),
        StatusCode::NO_CONTENT,
    ))
}

async fn admin_me(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<AdminSessionResponse>, AppError> {
    let (admin, _) = authenticate_admin(&state.pool, &jar).await?;
    Ok(Json(AdminSessionResponse {
        username: admin.username,
        role: admin.role,
        expires_at: Utc::now(),
    }))
}

#[derive(FromRow)]
struct TopStudentRow {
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

async fn admin_dashboard(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<AdminDashboardOverview>, AppError> {
    let _ = authenticate_admin(&state.pool, &jar).await?;

    let total_students = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM students")
        .fetch_one(&state.pool)
        .await?;
    let active_students =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM students WHERE account_status = 'ACTIVE'")
            .fetch_one(&state.pool)
            .await?;
    let blocked_students =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM students WHERE account_status = 'BLOCKED'")
            .fetch_one(&state.pool)
            .await?;
    let active_branches =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM branches WHERE is_active = TRUE")
            .fetch_one(&state.pool)
            .await?;
    let active_semesters =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM semesters WHERE is_active = TRUE")
            .fetch_one(&state.pool)
            .await?;

    let top_rows = sqlx::query_as::<_, TopStudentRow>(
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
        ORDER BY rank ASC
        LIMIT 5
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    let top_students = top_rows
        .into_iter()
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
        .collect();

    Ok(Json(AdminDashboardOverview {
        total_students,
        active_students,
        blocked_students,
        active_branches,
        active_semesters,
        top_students,
    }))
}

#[derive(Deserialize)]
pub struct StudentSearchQuery {
    pub q: Option<String>,
    pub branch_id: Option<Uuid>,
    pub semester: Option<String>,
}

#[derive(FromRow)]
struct AdminStudentRow {
    id: Uuid,
    full_name: String,
    phone_number: String,
    semester_code: String,
    branch_id: Uuid,
    branch_code: String,
    branch_name: String,
    account_status: String,
    total_score: i64,
    total_matches: i32,
    total_kills: i32,
    total_wins: i32,
    created_at: DateTime<Utc>,
}

impl From<AdminStudentRow> for AdminStudentRecord {
    fn from(r: AdminStudentRow) -> Self {
        Self {
            id: r.id,
            full_name: r.full_name,
            masked_phone: mask_phone(&r.phone_number),
            semester: r.semester_code,
            branch_id: r.branch_id,
            branch_code: r.branch_code,
            branch_name: r.branch_name,
            account_status: AccountStatus::from_db(&r.account_status),
            total_score: r.total_score,
            total_matches: r.total_matches,
            total_kills: r.total_kills,
            total_wins: r.total_wins,
            created_at: r.created_at,
        }
    }
}

async fn list_students(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(query): Query<StudentSearchQuery>,
) -> Result<Json<Vec<AdminStudentRecord>>, AppError> {
    let _ = authenticate_admin(&state.pool, &jar).await?;

    let search = query
        .q
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let semester = query
        .semester
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| !s.is_empty());

    let rows = sqlx::query_as::<_, AdminStudentRow>(
        r#"
        SELECT
            s.id, s.full_name, s.phone_number, s.semester_code, s.branch_id,
            b.code AS branch_code, b.name AS branch_name,
            s.account_status, s.total_score, s.total_matches, s.total_kills, s.total_wins,
            s.created_at
        FROM students s
        INNER JOIN branches b ON b.id = s.branch_id
        WHERE ($1::text IS NULL OR s.full_name ILIKE $1 OR s.phone_number LIKE $1)
          AND ($2::uuid IS NULL OR s.branch_id = $2)
          AND ($3::text IS NULL OR s.semester_code = $3)
        ORDER BY s.created_at DESC
        LIMIT 200
        "#,
    )
    .bind(search)
    .bind(query.branch_id)
    .bind(semester)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

async fn create_student(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<AdminCreateStudentRequest>,
) -> Result<(StatusCode, Json<AdminStudentRecord>), AppError> {
    let (admin, _) = authenticate_admin(&state.pool, &jar).await?;
    let full_name = validate_full_name(&payload.full_name).map_err(AppError::bad_request)?;
    let phone_number =
        validate_indian_phone(&payload.phone_number).map_err(AppError::bad_request)?;
    let semester = validate_semester_code(&payload.semester).map_err(AppError::bad_request)?;

    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM students WHERE phone_number = $1",
    )
    .bind(&phone_number)
    .fetch_one(&state.pool)
    .await?;

    if exists > 0 {
        return Err(AppError::conflict("Phone number already belongs to a registered student."));
    }

    let id = sqlx::query_scalar::<_, Uuid>(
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

    write_audit_log(
        &state.pool,
        admin.id,
        "CREATE_STUDENT",
        "STUDENT",
        Some(id),
        serde_json::json!({ "full_name": full_name, "semester": semester }),
    )
    .await?;

    let row = fetch_admin_student(&state.pool, id).await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

async fn update_student(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Json(payload): Json<AdminUpdateStudentRequest>,
) -> Result<Json<AdminStudentRecord>, AppError> {
    let (admin, _) = authenticate_admin(&state.pool, &jar).await?;
    let existing = fetch_admin_student(&state.pool, id).await?;

    let full_name = match payload.full_name {
        Some(name) => validate_full_name(&name).map_err(AppError::bad_request)?,
        None => existing.full_name,
    };
    let semester = match payload.semester {
        Some(sem) => validate_semester_code(&sem).map_err(AppError::bad_request)?,
        None => existing.semester_code,
    };
    let branch_id = payload.branch_id.unwrap_or(existing.branch_id);
    let account_status = match payload.account_status {
        Some(status) => status.as_str().to_string(),
        None => existing.account_status,
    };

    sqlx::query(
        r#"
        UPDATE students
        SET full_name = $1, semester_code = $2, branch_id = $3, account_status = $4, updated_at = NOW()
        WHERE id = $5
        "#,
    )
    .bind(&full_name)
    .bind(&semester)
    .bind(branch_id)
    .bind(&account_status)
    .bind(id)
    .execute(&state.pool)
    .await?;

    if account_status == "BLOCKED" {
        sqlx::query("UPDATE game_sessions SET revoked_at = NOW() WHERE student_id = $1 AND revoked_at IS NULL")
            .bind(id)
            .execute(&state.pool)
            .await?;
    }

    write_audit_log(
        &state.pool,
        admin.id,
        "UPDATE_STUDENT",
        "STUDENT",
        Some(id),
        serde_json::json!({ "account_status": account_status, "semester": semester }),
    )
    .await?;

    let updated = fetch_admin_student(&state.pool, id).await?;
    Ok(Json(updated.into()))
}

async fn fetch_admin_student(pool: &PgPool, id: Uuid) -> Result<AdminStudentRow, AppError> {
    sqlx::query_as::<_, AdminStudentRow>(
        r#"
        SELECT
            s.id, s.full_name, s.phone_number, s.semester_code, s.branch_id,
            b.code AS branch_code, b.name AS branch_name,
            s.account_status, s.total_score, s.total_matches, s.total_kills, s.total_wins,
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

#[derive(FromRow)]
struct BranchDb {
    id: Uuid,
    code: String,
    name: String,
    is_active: bool,
}

impl From<BranchDb> for BranchOption {
    fn from(b: BranchDb) -> Self {
        Self {
            id: b.id,
            code: b.code,
            name: b.name,
            is_active: b.is_active,
        }
    }
}

async fn list_branches(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<Vec<BranchOption>>, AppError> {
    let _ = authenticate_admin(&state.pool, &jar).await?;
    let rows = sqlx::query_as::<_, BranchDb>(
        "SELECT id, code, name, is_active FROM branches ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

async fn create_branch(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<CreateBranchRequest>,
) -> Result<(StatusCode, Json<BranchOption>), AppError> {
    let (admin, _) = authenticate_admin(&state.pool, &jar).await?;
    let code = payload.code.trim().to_ascii_uppercase();
    let name = payload.name.trim().to_string();
    if code.len() < 2 || code.len() > 16 {
        return Err(AppError::bad_request("Branch code must be 2 to 16 characters."));
    }
    if name.len() < 3 || name.len() > 120 {
        return Err(AppError::bad_request("Branch name must be 3 to 120 characters."));
    }

    let existing = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM branches WHERE code = $1")
        .bind(&code)
        .fetch_one(&state.pool)
        .await?;
    if existing > 0 {
        return Err(AppError::conflict("Branch code already exists."));
    }

    let branch = sqlx::query_as::<_, BranchDb>(
        r#"
        INSERT INTO branches (code, name)
        VALUES ($1, $2)
        RETURNING id, code, name, is_active
        "#,
    )
    .bind(&code)
    .bind(&name)
    .fetch_one(&state.pool)
    .await?;

    write_audit_log(
        &state.pool,
        admin.id,
        "CREATE_BRANCH",
        "BRANCH",
        Some(branch.id),
        serde_json::json!({ "code": branch.code, "name": branch.name }),
    )
    .await?;

    Ok((StatusCode::CREATED, Json(branch.into())))
}

async fn update_branch(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateBranchRequest>,
) -> Result<Json<BranchOption>, AppError> {
    let (admin, _) = authenticate_admin(&state.pool, &jar).await?;
    let existing = sqlx::query_as::<_, BranchDb>(
        "SELECT id, code, name, is_active FROM branches WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    let code = payload
        .code
        .map(|c| c.trim().to_ascii_uppercase())
        .unwrap_or(existing.code);
    let name = payload
        .name
        .map(|n| n.trim().to_string())
        .unwrap_or(existing.name);
    let is_active = payload.is_active.unwrap_or(existing.is_active);

    let updated = sqlx::query_as::<_, BranchDb>(
        r#"
        UPDATE branches
        SET code = $1, name = $2, is_active = $3, updated_at = NOW()
        WHERE id = $4
        RETURNING id, code, name, is_active
        "#,
    )
    .bind(&code)
    .bind(&name)
    .bind(is_active)
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    write_audit_log(
        &state.pool,
        admin.id,
        "UPDATE_BRANCH",
        "BRANCH",
        Some(id),
        serde_json::json!({ "code": updated.code, "is_active": updated.is_active }),
    )
    .await?;

    Ok(Json(updated.into()))
}

#[derive(FromRow)]
struct SemesterDb {
    id: Uuid,
    code: String,
    label: String,
    sort_order: i32,
    is_active: bool,
}

impl From<SemesterDb> for SemesterOption {
    fn from(s: SemesterDb) -> Self {
        Self {
            id: s.id,
            code: s.code,
            label: s.label,
            sort_order: s.sort_order,
            is_active: s.is_active,
        }
    }
}

async fn list_semesters(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<Vec<SemesterOption>>, AppError> {
    let _ = authenticate_admin(&state.pool, &jar).await?;
    let rows = sqlx::query_as::<_, SemesterDb>(
        "SELECT id, code, label, sort_order, is_active FROM semesters ORDER BY sort_order ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

async fn update_semester(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateSemesterRequest>,
) -> Result<Json<SemesterOption>, AppError> {
    let (admin, _) = authenticate_admin(&state.pool, &jar).await?;
    let existing = sqlx::query_as::<_, SemesterDb>(
        "SELECT id, code, label, sort_order, is_active FROM semesters WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    let label = payload
        .label
        .map(|l| l.trim().to_string())
        .unwrap_or(existing.label);
    let is_active = payload.is_active.unwrap_or(existing.is_active);

    let updated = sqlx::query_as::<_, SemesterDb>(
        r#"
        UPDATE semesters
        SET label = $1, is_active = $2
        WHERE id = $3
        RETURNING id, code, label, sort_order, is_active
        "#,
    )
    .bind(&label)
    .bind(is_active)
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    write_audit_log(
        &state.pool,
        admin.id,
        "UPDATE_SEMESTER",
        "SEMESTER",
        Some(id),
        serde_json::json!({ "code": updated.code, "is_active": updated.is_active }),
    )
    .await?;

    Ok(Json(updated.into()))
}
