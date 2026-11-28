use gloo_net::http::Request;
use sba_shared::{
    AdminCreateStudentRequest, AdminDashboardOverview, AdminLoginRequest, AdminSessionResponse,
    AdminStudentRecord, AdminUpdateStudentRequest, ApiErrorResponse, AuthSessionResponse,
    BranchOption, CreateBranchRequest, CreateRoomRequest, HealthResponse, JoinRoomCodeRequest,
    LeaderboardEntry, RegisterStudentRequest, RegistrationOptionsResponse, RoomDetailResponse,
    RoomSummary, SemesterOption, StudentAccessRequest, StudentProfile, UpdateBranchRequest,
    UpdateProfileRequest, UpdateSemesterRequest,
};
use serde::{Serialize, de::DeserializeOwned};
use uuid::Uuid;
use web_sys::RequestCredentials;

async fn parse_response<T: DeserializeOwned>(resp: gloo_net::http::Response) -> Result<T, String> {
    if resp.ok() {
        resp.json::<T>()
            .await
            .map_err(|e| format!("Failed to parse server response: {e}"))
    } else {
        let status = resp.status();
        if let Ok(err) = resp.json::<ApiErrorResponse>().await {
            Err(err.error)
        } else {
            Err(format!("Request failed with status {status}"))
        }
    }
}

async fn get_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let resp = Request::get(url)
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

async fn post_json<B: Serialize, T: DeserializeOwned>(url: &str, body: &B) -> Result<T, String> {
    let req = Request::post(url)
        .credentials(RequestCredentials::Include)
        .json(body)
        .map_err(|e| format!("Serialization error: {e}"))?;
    let resp = req.send().await.map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

async fn patch_json<B: Serialize, T: DeserializeOwned>(url: &str, body: &B) -> Result<T, String> {
    let req = Request::patch(url)
        .credentials(RequestCredentials::Include)
        .json(body)
        .map_err(|e| format!("Serialization error: {e}"))?;
    let resp = req.send().await.map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

pub async fn fetch_health() -> Result<HealthResponse, String> {
    get_json("/api/health").await
}

pub async fn fetch_options() -> Result<RegistrationOptionsResponse, String> {
    get_json("/api/meta/options").await
}

pub async fn register_student(req: RegisterStudentRequest) -> Result<AuthSessionResponse, String> {
    post_json("/api/students/register", &req).await
}

pub async fn access_student(req: StudentAccessRequest) -> Result<AuthSessionResponse, String> {
    post_json("/api/students/access", &req).await
}

pub async fn logout_student() -> Result<(), String> {
    let resp = Request::post("/api/students/logout")
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if resp.ok() {
        Ok(())
    } else {
        Err("Failed to log out".to_string())
    }
}

pub async fn fetch_me() -> Result<StudentProfile, String> {
    get_json("/api/students/me").await
}

pub async fn update_me(req: UpdateProfileRequest) -> Result<StudentProfile, String> {
    patch_json("/api/students/me", &req).await
}

pub async fn fetch_leaderboard_preview(limit: usize) -> Result<Vec<LeaderboardEntry>, String> {
    get_json(&format!("/api/leaderboard/preview?limit={limit}")).await
}

pub async fn admin_login(req: AdminLoginRequest) -> Result<AdminSessionResponse, String> {
    post_json("/api/admin/login", &req).await
}

pub async fn admin_logout() -> Result<(), String> {
    let resp = Request::post("/api/admin/logout")
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if resp.ok() {
        Ok(())
    } else {
        Err("Failed to log out admin".to_string())
    }
}

pub async fn admin_me() -> Result<AdminSessionResponse, String> {
    get_json("/api/admin/me").await
}

pub async fn admin_dashboard() -> Result<AdminDashboardOverview, String> {
    get_json("/api/admin/dashboard").await
}

pub async fn admin_list_students(
    q: &str,
    branch_id: Option<Uuid>,
    semester: &str,
) -> Result<Vec<AdminStudentRecord>, String> {
    let mut params = Vec::new();
    if !q.trim().is_empty() {
        params.push(format!("q={}", q.trim()));
    }
    if let Some(b) = branch_id {
        params.push(format!("branch_id={b}"));
    }
    if !semester.trim().is_empty() {
        params.push(format!("semester={}", semester.trim()));
    }
    let query = if params.is_empty() {
        String::new()
    } else {
        format!("?{}", params.join("&"))
    };
    get_json(&format!("/api/admin/students{query}")).await
}

pub async fn admin_create_student(
    req: AdminCreateStudentRequest,
) -> Result<AdminStudentRecord, String> {
    post_json("/api/admin/students", &req).await
}

pub async fn admin_update_student(
    id: Uuid,
    req: AdminUpdateStudentRequest,
) -> Result<AdminStudentRecord, String> {
    patch_json(&format!("/api/admin/students/{id}"), &req).await
}

pub async fn admin_list_branches() -> Result<Vec<BranchOption>, String> {
    get_json("/api/admin/branches").await
}

pub async fn admin_create_branch(req: CreateBranchRequest) -> Result<BranchOption, String> {
    post_json("/api/admin/branches", &req).await
}

pub async fn admin_update_branch(
    id: Uuid,
    req: UpdateBranchRequest,
) -> Result<BranchOption, String> {
    patch_json(&format!("/api/admin/branches/{id}"), &req).await
}

pub async fn admin_list_semesters() -> Result<Vec<SemesterOption>, String> {
    get_json("/api/admin/semesters").await
}

pub async fn admin_update_semester(
    id: Uuid,
    req: UpdateSemesterRequest,
) -> Result<SemesterOption, String> {
    patch_json(&format!("/api/admin/semesters/{id}"), &req).await
}

pub async fn list_rooms() -> Result<Vec<RoomSummary>, String> {
    get_json("/api/rooms").await
}

pub async fn get_room(id: Uuid) -> Result<RoomDetailResponse, String> {
    get_json(&format!("/api/rooms/{id}")).await
}

pub async fn create_room(req: CreateRoomRequest) -> Result<RoomSummary, String> {
    post_json("/api/rooms", &req).await
}

pub async fn join_room(id: Uuid) -> Result<RoomDetailResponse, String> {
    let resp = Request::post(&format!("/api/rooms/{id}/join"))
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}

pub async fn join_room_by_code(room_code: String) -> Result<RoomDetailResponse, String> {
    post_json("/api/rooms/join-code", &JoinRoomCodeRequest { room_code }).await
}

pub async fn leave_room(id: Uuid) -> Result<(), String> {
    let resp = Request::post(&format!("/api/rooms/{id}/leave"))
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if resp.ok() {
        Ok(())
    } else {
        Err("Failed to leave room".to_string())
    }
}

pub async fn start_room(id: Uuid) -> Result<RoomSummary, String> {
    let resp = Request::post(&format!("/api/rooms/{id}/start"))
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_response(resp).await
}
