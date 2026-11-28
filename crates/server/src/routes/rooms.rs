use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use axum_extra::extract::cookie::CookieJar;
use sba_shared::{
    CreateRoomRequest, JoinRoomCodeRequest, RoomDetailResponse, RoomSummary,
};
use uuid::Uuid;

use crate::{AppState, auth::authenticate_student, error::AppError};

pub fn room_routes() -> Router<AppState> {
    Router::new()
        .route("/api/rooms", get(list_rooms).post(create_room))
        .route("/api/rooms/join-code", post(join_room_by_code))
        .route("/api/rooms/{id}", get(get_room))
        .route("/api/rooms/{id}/join", post(join_room))
        .route("/api/rooms/{id}/leave", post(leave_room))
        .route("/api/rooms/{id}/start", post(start_room))
}

async fn list_rooms(State(state): State<AppState>) -> Result<Json<Vec<RoomSummary>>, AppError> {
    Ok(Json(state.rooms.list_rooms().await))
}

async fn get_room(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<RoomDetailResponse>, AppError> {
    Ok(Json(state.rooms.get_room_detail(id).await?))
}

async fn create_room(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<CreateRoomRequest>,
) -> Result<(StatusCode, Json<RoomSummary>), AppError> {
    let (student, _) = authenticate_student(&state.pool, &jar).await?;
    let summary = state.rooms.create_room(&student, payload).await?;
    Ok((StatusCode::CREATED, Json(summary)))
}

async fn join_room(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
) -> Result<Json<RoomDetailResponse>, AppError> {
    let (student, _) = authenticate_student(&state.pool, &jar).await?;
    let detail = state.rooms.join_room(&student, id).await?;
    Ok(Json(detail))
}

async fn join_room_by_code(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<JoinRoomCodeRequest>,
) -> Result<Json<RoomDetailResponse>, AppError> {
    let (student, _) = authenticate_student(&state.pool, &jar).await?;
    let detail = state
        .rooms
        .join_room_by_code(&student, &payload.room_code)
        .await?;
    Ok(Json(detail))
}

async fn leave_room(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let (student, _) = authenticate_student(&state.pool, &jar).await?;
    state.rooms.leave_room(student.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn start_room(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(id): Path<Uuid>,
) -> Result<Json<RoomSummary>, AppError> {
    let (student, _) = authenticate_student(&state.pool, &jar).await?;
    let summary = state.rooms.start_room(student.id, id, true).await?;
    Ok(Json(summary))
}
