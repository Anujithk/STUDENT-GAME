use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use sba_shared::{
    AccountStatus, AdminLoginRequest, AdminUpdateStudentRequest, AuthSessionResponse,
    CreateBranchRequest, RegisterStudentRequest, RegistrationOptionsResponse, StudentAccessRequest,
    StudentProfile,
};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use sba_server::{AppState, bootstrap_admin, build_router, config::AppConfig, run_migrations};

async fn setup_test_app() -> Option<(axum::Router, sqlx::PgPool, AppConfig)> {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .ok()?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .ok()?;

    run_migrations(&pool).await.ok()?;

    let mut config = AppConfig::from_env();
    config.admin_username = "test_admin".to_string();
    config.admin_password = "TestAdmin#Password2026".to_string();
    bootstrap_admin(&pool, &config).await.ok()?;

    let router = build_router(AppState {
        pool: pool.clone(),
        config: config.clone(),
    });
    Some((router, pool, config))
}

fn extract_cookie(resp: &axum::response::Response, name: &str) -> Option<String> {
    resp.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find_map(|s| {
            let prefix = format!("{name}=");
            if s.starts_with(&prefix) {
                s.split(';').next().map(ToString::to_string)
            } else {
                None
            }
        })
}

#[tokio::test]
async fn end_to_end_student_and_admin_flows() {
    let Some((app, pool, config)) = setup_test_app().await else {
        eprintln!("Skipping DB integration test: set DATABASE_URL or TEST_DATABASE_URL to run.");
        return;
    };

    // Unique 10-digit Indian phone for this test run
    let suffix = (chrono::Utc::now().timestamp_millis() % 100_000_000) as u64;
    let phone = format!("98{:08}", suffix);

    // 1. Check health & registration options
    let resp = app
        .clone()
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let opts_resp = app
        .clone()
        .oneshot(
            Request::get("/api/meta/options")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(opts_resp.status(), StatusCode::OK);
    let opts_bytes = opts_resp.into_body().collect().await.unwrap().to_bytes();
    let opts: RegistrationOptionsResponse = serde_json::from_slice(&opts_bytes).unwrap();
    assert!(!opts.branches.is_empty());
    assert_eq!(opts.semesters.len(), 8);
    let branch_id = opts.branches[0].id;

    // 2. Register student
    let reg_body = serde_json::to_vec(&RegisterStudentRequest {
        full_name: "Test Student Alpha".to_string(),
        phone_number: phone.clone(),
        semester: "S4".to_string(),
        branch_id,
    })
    .unwrap();
    let reg_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/students/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(reg_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_resp.status(), StatusCode::CREATED);
    let student_cookie = extract_cookie(&reg_resp, "sba_session").expect("session cookie");
    let reg_json: AuthSessionResponse =
        serde_json::from_slice(&reg_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(reg_json.student.full_name, "Test Student Alpha");
    assert!(reg_json.student.masked_phone.starts_with("******"));

    // 3. Reject duplicate phone registration
    let dup_body = serde_json::to_vec(&RegisterStudentRequest {
        full_name: "Duplicate Student".to_string(),
        phone_number: phone.clone(),
        semester: "S4".to_string(),
        branch_id,
    })
    .unwrap();
    let dup_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/students/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(dup_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dup_resp.status(), StatusCode::CONFLICT);

    // 4. Student cannot access admin dashboard
    let unauth_admin = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/admin/dashboard")
                .header(header::COOKIE, &student_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth_admin.status(), StatusCode::UNAUTHORIZED);

    // 5. Fetch /api/students/me and log out
    let me_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/students/me")
                .header(header::COOKIE, &student_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(me_resp.status(), StatusCode::OK);
    let me_profile: StudentProfile =
        serde_json::from_slice(&me_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(me_profile.id, reg_json.student.id);

    let logout_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/students/logout")
                .header(header::COOKIE, &student_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(logout_resp.status(), StatusCode::NO_CONTENT);

    let me_after_logout = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/students/me")
                .header(header::COOKIE, &student_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(me_after_logout.status(), StatusCode::UNAUTHORIZED);

    // 6. Returning student access
    let access_body = serde_json::to_vec(&StudentAccessRequest {
        full_name: "Test Student Alpha".to_string(),
        phone_number: phone.clone(),
        semester: "S4".to_string(),
        branch_id,
    })
    .unwrap();
    let access_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/students/access")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(access_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(access_resp.status(), StatusCode::OK);
    let new_cookie = extract_cookie(&access_resp, "sba_session").unwrap();

    // 7. Admin login, block student, verify student session revoked
    let admin_login_body = serde_json::to_vec(&AdminLoginRequest {
        username: config.admin_username.clone(),
        password: config.admin_password.clone(),
    })
    .unwrap();
    let admin_login_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(admin_login_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(admin_login_resp.status(), StatusCode::OK);
    let admin_cookie = extract_cookie(&admin_login_resp, "sba_admin_session").unwrap();

    let block_body = serde_json::to_vec(&AdminUpdateStudentRequest {
        full_name: None,
        semester: None,
        branch_id: None,
        account_status: Some(AccountStatus::Blocked),
    })
    .unwrap();
    let block_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri(format!("/api/admin/students/{}", reg_json.student.id))
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &admin_cookie)
                .body(Body::from(block_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(block_resp.status(), StatusCode::OK);

    let me_blocked = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/students/me")
                .header(header::COOKIE, &new_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(me_blocked.status(), StatusCode::UNAUTHORIZED);

    // 8. Admin branch create test (unique code)
    let b_code = format!("T{}", suffix % 100_000);
    let branch_body = serde_json::to_vec(&CreateBranchRequest {
        code: b_code.clone(),
        name: "Test Engineering Branch".to_string(),
    })
    .unwrap();
    let branch_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/branches")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &admin_cookie)
                .body(Body::from(branch_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(branch_resp.status(), StatusCode::CREATED);

    // Cleanup test records
    let _ = sqlx::query("DELETE FROM students WHERE id = $1")
        .bind(reg_json.student.id)
        .execute(&pool)
        .await;
    let _ = sqlx::query("DELETE FROM branches WHERE code = $1")
        .bind(&b_code)
        .execute(&pool)
        .await;
}
