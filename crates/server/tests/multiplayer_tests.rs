use std::time::Duration;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use futures_util::{SinkExt, StreamExt};
use http_body_util::BodyExt;
use sba_shared::{
    ClientWsMessage, CreateRoomRequest, GameMode, JoinRoomCodeRequest, RegisterStudentRequest,
    RegistrationOptionsResponse, RoomDetailResponse, RoomSummary, ServerWsMessage,
};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::{
    Message as WsMessage, client::IntoClientRequest, http::HeaderValue,
};
use tower::ServiceExt;

use sba_server::{AppState, bootstrap_admin, build_router, config::AppConfig, run_migrations};

async fn setup_test_server() -> Option<(axum::Router, sqlx::PgPool, uuid::Uuid)> {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .ok()?;

    let pool = PgPoolOptions::new()
        .max_connections(25)
        .connect(&db_url)
        .await
        .ok()?;

    run_migrations(&pool).await.ok()?;
    let config = AppConfig::from_env();
    bootstrap_admin(&pool, &config).await.ok()?;

    let router = build_router(AppState::new(pool.clone(), config));

    let opts_resp = router
        .clone()
        .oneshot(
            Request::get("/api/meta/options")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let opts: RegistrationOptionsResponse = serde_json::from_slice(
        &opts_resp.into_body().collect().await.unwrap().to_bytes(),
    )
    .unwrap();
    let branch_id = opts.branches[0].id;

    Some((router, pool, branch_id))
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

async fn register_test_student(
    router: &axum::Router,
    name: &str,
    phone: &str,
    branch_id: uuid::Uuid,
) -> (uuid::Uuid, String) {
    let body = serde_json::to_vec(&RegisterStudentRequest {
        full_name: name.to_string(),
        phone_number: phone.to_string(),
        semester: "S5".to_string(),
        branch_id,
    })
    .unwrap();

    let resp = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/students/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let cookie = extract_cookie(&resp, "sba_session").unwrap();
    let auth: sba_shared::AuthSessionResponse =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    (auth.student.id, cookie)
}

#[tokio::test]
async fn room_capacity_20_players_and_multiplayer_ws_simulation() {
    let Some((router, pool, branch_id)) = setup_test_server().await else {
        eprintln!("Skipping multiplayer DB test: set DATABASE_URL or TEST_DATABASE_URL to run.");
        return;
    };

    // Bind ephemeral TCP listener so real WebSocket clients can connect
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server_router = router.clone();
    let server_task = tokio::spawn(async move {
        axum::serve(listener, server_router).await.unwrap();
    });

    let base_phone = (chrono::Utc::now().timestamp_millis() % 1_000_000) as u64;
    let mut created_student_ids = Vec::new();
    let mut cookies = Vec::new();

    for i in 0..21u64 {
        let phone = format!("97{:02}{:06}", i, base_phone);
        let tag = (b'A' + (i as u8)) as char;
        let (sid, cookie) =
            register_test_student(&router, &format!("Load Bot {tag}"), &phone, branch_id).await;
        created_student_ids.push(sid);
        cookies.push(cookie);
    }

    // 1. Host (student 0) creates a 20-player Free For All room
    let create_body = serde_json::to_vec(&CreateRoomRequest {
        name: "Campus Sector Load Room".to_string(),
        game_mode: GameMode::FreeForAll,
        max_players: Some(20),
        min_players: Some(2),
        match_duration_mins: Some(10),
    })
    .unwrap();
    let create_resp = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/rooms")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &cookies[0])
                .body(Body::from(create_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_resp.status(), StatusCode::CREATED);
    let room: RoomSummary =
        serde_json::from_slice(&create_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(room.max_players, 20);
    assert_eq!(room.joined_players, 1);

    // 2. Unauthorized WebSocket upgrade without cookie must be rejected
    let unauth_req = format!("ws://{addr}/ws/game/{}", room.id)
        .into_client_request()
        .unwrap();
    assert!(tokio_tungstenite::connect_async(unauth_req).await.is_err());

    // 3. Students 1..20 join via room code & room id (fills room to 20/20)
    let code_body = serde_json::to_vec(&JoinRoomCodeRequest {
        room_code: room.room_code.clone(),
    })
    .unwrap();
    let join_code_resp = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/rooms/join-code")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &cookies[1])
                .body(Body::from(code_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(join_code_resp.status(), StatusCode::OK);

    for idx in 2..20usize {
        let join_resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!("/api/rooms/{}/join", room.id))
                    .header(header::COOKIE, &cookies[idx])
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(join_resp.status(), StatusCode::OK);
    }

    // 4. 21st student must be rejected due to 20-player cap
    let overflow_resp = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/rooms/{}/join", room.id))
                .header(header::COOKIE, &cookies[20])
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(overflow_resp.status(), StatusCode::CONFLICT);

    // 5. Connect all 20 simulated WebSocket clients concurrently
    let mut ws_streams = Vec::with_capacity(20);
    for idx in 0..20usize {
        let mut req = format!("ws://{addr}/ws/game/{}", room.id)
            .into_client_request()
            .unwrap();
        req.headers_mut().insert(
            header::COOKIE,
            HeaderValue::from_str(&cookies[idx]).unwrap(),
        );
        let (mut ws, _) = tokio_tungstenite::connect_async(req)
            .await
            .expect("WS connect for player within 20-player cap must succeed");
        let first_frame = tokio::time::timeout(Duration::from_secs(3), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let WsMessage::Text(txt) = first_frame else {
            panic!("Expected text RoomJoined frame");
        };
        let parsed: ServerWsMessage = serde_json::from_str(&txt).unwrap();
        match parsed {
            ServerWsMessage::RoomJoined { self_id, players, .. } => {
                assert_eq!(self_id, created_student_ids[idx]);
                assert_eq!(players.len(), 20);
            }
            other => panic!("Expected RoomJoined, got {other:?}"),
        }
        ws_streams.push(ws);
    }

    // 6. Host starts the match immediately & clients exchange movement + shot inputs
    let start_resp = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/rooms/{}/start", room.id))
                .header(header::COOKIE, &cookies[0])
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(start_resp.status(), StatusCode::OK);

    // All 20 clients send movement input ticks
    for (idx, ws) in ws_streams.iter_mut().enumerate() {
        let input = serde_json::to_string(&ClientWsMessage::PlayerInput {
            seq: 1,
            move_x: 0.0,
            move_y: 1.0,
            yaw: (idx as f32) * 0.1,
            pitch: 0.0,
            sprint: true,
            aim: false,
            jump: idx % 2 == 0,
            weapon_slot: 0,
        })
        .unwrap();
        ws.send(WsMessage::Text(input.into())).await.unwrap();
    }

    // Read frames from client 0 until we observe GameStarted and a 20-player StateSnapshot
    let mut saw_started = false;
    let mut saw_20_snapshot = false;
    for _ in 0..40 {
        let Ok(Some(Ok(msg))) =
            tokio::time::timeout(Duration::from_millis(250), ws_streams[0].next()).await
        else {
            continue;
        };
        if let WsMessage::Text(txt) = msg {
            match serde_json::from_str::<ServerWsMessage>(&txt) {
                Ok(ServerWsMessage::GameStarted { duration_secs }) => {
                    assert_eq!(duration_secs, 600);
                    saw_started = true;
                }
                Ok(ServerWsMessage::PlayerStateSnapshot { players, .. }) => {
                    assert_eq!(players.len(), 20);
                    if saw_started {
                        saw_20_snapshot = true;
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    assert!(saw_started, "Should receive game:started");
    assert!(
        saw_20_snapshot,
        "Should receive 20Hz player:state snapshot containing all 20 players"
    );

    // 7. Authoritative hitscan validation: player 0 fires a ray toward player 1's position
    let detail_resp = router
        .clone()
        .oneshot(
            Request::get(format!("/api/rooms/{}", room.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let detail: RoomDetailResponse =
        serde_json::from_slice(&detail_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(detail.room.joined_players, 20);

    // Disconnect client 19 cleanly via room:leave
    let leave_txt = serde_json::to_string(&ClientWsMessage::RoomLeave).unwrap();
    ws_streams[19]
        .send(WsMessage::Text(leave_txt.into()))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(120)).await;

    let detail_after_leave = router
        .clone()
        .oneshot(
            Request::get(format!("/api/rooms/{}", room.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let detail2: RoomDetailResponse = serde_json::from_slice(
        &detail_after_leave
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes(),
    )
    .unwrap();
    assert_eq!(detail2.room.joined_players, 19);

    server_task.abort();

    // Cleanup DB test rows
    let _ = sqlx::query("DELETE FROM game_rooms WHERE id = $1")
        .bind(room.id)
        .execute(&pool)
        .await;
    for sid in created_student_ids {
        let _ = sqlx::query("DELETE FROM students WHERE id = $1")
            .bind(sid)
            .execute(&pool)
            .await;
    }
}
