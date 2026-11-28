use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountStatus {
    Active,
    Blocked,
}

impl AccountStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Blocked => "BLOCKED",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "BLOCKED" => Self::Blocked,
            _ => Self::Active,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BranchOption {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SemesterOption {
    pub id: Uuid,
    pub code: String,
    pub label: String,
    pub sort_order: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrationOptionsResponse {
    pub branches: Vec<BranchOption>,
    pub semesters: Vec<SemesterOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterStudentRequest {
    pub full_name: String,
    pub phone_number: String,
    pub semester: String,
    pub branch_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentAccessRequest {
    pub full_name: String,
    pub phone_number: String,
    pub semester: String,
    pub branch_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProfileRequest {
    pub full_name: String,
    pub semester: String,
    pub branch_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StudentProfile {
    pub id: Uuid,
    pub full_name: String,
    pub masked_phone: String,
    pub semester: String,
    pub branch_id: Uuid,
    pub branch_code: String,
    pub branch_name: String,
    pub account_status: AccountStatus,
    pub total_score: i64,
    pub total_matches: i32,
    pub total_kills: i32,
    pub total_deaths: i32,
    pub total_assists: i32,
    pub total_wins: i32,
    pub highest_score: i32,
    pub current_rank: Option<i64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSessionResponse {
    pub student: StudentProfile,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub rank: i64,
    pub student_id: Uuid,
    pub full_name: String,
    pub branch_code: String,
    pub semester: String,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub wins: i32,
    pub score: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub database: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorResponse {
    pub error: String,
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminLoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminSessionResponse {
    pub username: String,
    pub role: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminDashboardOverview {
    pub total_students: i64,
    pub active_students: i64,
    pub blocked_students: i64,
    pub active_branches: i64,
    pub active_semesters: i64,
    pub top_students: Vec<LeaderboardEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminStudentRecord {
    pub id: Uuid,
    pub full_name: String,
    pub masked_phone: String,
    pub semester: String,
    pub branch_id: Uuid,
    pub branch_code: String,
    pub branch_name: String,
    pub account_status: AccountStatus,
    pub total_score: i64,
    pub total_matches: i32,
    pub total_kills: i32,
    pub total_wins: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminCreateStudentRequest {
    pub full_name: String,
    pub phone_number: String,
    pub semester: String,
    pub branch_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminUpdateStudentRequest {
    pub full_name: Option<String>,
    pub semester: Option<String>,
    pub branch_id: Option<Uuid>,
    pub account_status: Option<AccountStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBranchRequest {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateBranchRequest {
    pub code: Option<String>,
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSemesterRequest {
    pub label: Option<String>,
    pub is_active: Option<bool>,
}
