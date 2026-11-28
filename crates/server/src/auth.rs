use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{DateTime, Duration, Utc};
use rand::RngCore;
use sba_shared::{AccountStatus, StudentProfile, mask_phone};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::AppError;

pub const STUDENT_SESSION_COOKIE: &str = "sba_session";
pub const ADMIN_SESSION_COOKIE: &str = "sba_admin_session";

pub fn generate_session_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn hash_token(raw_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw_token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Failed to hash password: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn build_session_cookie(
    name: &'static str,
    token: String,
    ttl_hours: i64,
    secure: bool,
) -> Cookie<'static> {
    Cookie::build((name, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(time_duration_hours(ttl_hours))
        .build()
}

pub fn clear_session_cookie(name: &'static str, secure: bool) -> Cookie<'static> {
    Cookie::build((name, ""))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(time::Duration::ZERO)
        .build()
}

fn time_duration_hours(hours: i64) -> time::Duration {
    time::Duration::hours(hours)
}

#[derive(Debug, FromRow)]
pub struct StudentRow {
    pub id: Uuid,
    pub full_name: String,
    pub phone_number: String,
    pub semester_code: String,
    pub branch_id: Uuid,
    pub branch_code: String,
    pub branch_name: String,
    pub account_status: String,
    pub total_score: i64,
    pub total_matches: i32,
    pub total_kills: i32,
    pub total_deaths: i32,
    pub total_assists: i32,
    pub total_wins: i32,
    pub highest_score: i32,
    pub created_at: DateTime<Utc>,
}

impl StudentRow {
    pub fn into_profile(self, current_rank: Option<i64>) -> StudentProfile {
        StudentProfile {
            id: self.id,
            full_name: self.full_name,
            masked_phone: mask_phone(&self.phone_number),
            semester: self.semester_code,
            branch_id: self.branch_id,
            branch_code: self.branch_code,
            branch_name: self.branch_name,
            account_status: AccountStatus::from_db(&self.account_status),
            total_score: self.total_score,
            total_matches: self.total_matches,
            total_kills: self.total_kills,
            total_deaths: self.total_deaths,
            total_assists: self.total_assists,
            total_wins: self.total_wins,
            highest_score: self.highest_score,
            current_rank,
            created_at: self.created_at,
        }
    }
}

pub async fn issue_student_session(
    pool: &PgPool,
    student_id: Uuid,
    ttl_hours: i64,
) -> Result<(String, DateTime<Utc>), AppError> {
    let raw_token = generate_session_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = Utc::now() + Duration::hours(ttl_hours);

    sqlx::query(
        r#"
        INSERT INTO game_sessions (student_id, token_hash, expires_at)
        VALUES ($1, $2, $3)
        "#,
    )
    .bind(student_id)
    .bind(&token_hash)
    .bind(expires_at)
    .execute(pool)
    .await?;

    Ok((raw_token, expires_at))
}

pub async fn authenticate_student(
    pool: &PgPool,
    jar: &CookieJar,
) -> Result<(StudentRow, String), AppError> {
    let cookie = jar
        .get(STUDENT_SESSION_COOKIE)
        .ok_or_else(|| AppError::unauthorized("No active student session found."))?;
    let token_hash = hash_token(cookie.value());

    let student = sqlx::query_as::<_, StudentRow>(
        r#"
        SELECT
            s.id, s.full_name, s.phone_number, s.semester_code, s.branch_id,
            b.code AS branch_code, b.name AS branch_name,
            s.account_status, s.total_score, s.total_matches, s.total_kills,
            s.total_deaths, s.total_assists, s.total_wins, s.highest_score,
            s.created_at
        FROM game_sessions gs
        INNER JOIN students s ON s.id = gs.student_id
        INNER JOIN branches b ON b.id = s.branch_id
        WHERE gs.token_hash = $1
          AND gs.revoked_at IS NULL
          AND gs.expires_at > NOW()
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::unauthorized("Session is invalid or expired."))?;

    if student.account_status == "BLOCKED" {
        return Err(AppError::forbidden(
            "This student account has been blocked by an administrator.",
        ));
    }

    Ok((student, token_hash))
}

#[derive(Debug, FromRow)]
pub struct AdminUserRow {
    pub id: Uuid,
    pub username: String,
    pub role: String,
}

pub async fn issue_admin_session(
    pool: &PgPool,
    admin_id: Uuid,
    ttl_hours: i64,
) -> Result<(String, DateTime<Utc>), AppError> {
    let raw_token = generate_session_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = Utc::now() + Duration::hours(ttl_hours);

    sqlx::query(
        r#"
        INSERT INTO admin_sessions (admin_id, token_hash, expires_at)
        VALUES ($1, $2, $3)
        "#,
    )
    .bind(admin_id)
    .bind(&token_hash)
    .bind(expires_at)
    .execute(pool)
    .await?;

    Ok((raw_token, expires_at))
}

pub async fn authenticate_admin(
    pool: &PgPool,
    jar: &CookieJar,
) -> Result<(AdminUserRow, String), AppError> {
    let cookie = jar
        .get(ADMIN_SESSION_COOKIE)
        .ok_or_else(|| AppError::unauthorized("Administrator authentication required."))?;
    let token_hash = hash_token(cookie.value());

    let admin = sqlx::query_as::<_, AdminUserRow>(
        r#"
        SELECT au.id, au.username, au.role
        FROM admin_sessions ads
        INNER JOIN admin_users au ON au.id = ads.admin_id
        WHERE ads.token_hash = $1
          AND ads.revoked_at IS NULL
          AND ads.expires_at > NOW()
          AND au.is_active = TRUE
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::unauthorized("Administrator session is invalid or expired."))?;

    Ok((admin, token_hash))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_hashing_and_password_verification() {
        let token = generate_session_token();
        assert_eq!(token.len(), 64);
        let h1 = hash_token(&token);
        let h2 = hash_token(&token);
        assert_eq!(h1, h2);
        assert_ne!(h1, token);

        let pw_hash = hash_password("SecretArena#2026").unwrap();
        assert!(verify_password("SecretArena#2026", &pw_hash));
        assert!(!verify_password("WrongPassword", &pw_hash));
    }
}
