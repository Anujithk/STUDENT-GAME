use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub server_addr: String,
    pub session_ttl_hours: i64,
    pub admin_session_ttl_hours: i64,
    pub admin_username: String,
    pub admin_password: String,
    pub static_dir: String,
    pub cookie_secure: bool,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| {
            "postgres://postgres:postgres@127.0.0.1:5432/student_battle_arena".to_string()
        });
        let server_addr = env::var("SERVER_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
        let session_ttl_hours = env::var("SESSION_TTL_HOURS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(24);
        let admin_session_ttl_hours = env::var("ADMIN_SESSION_TTL_HOURS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(8);
        let admin_username = env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
        let admin_password =
            env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "Admin@Arena2026!".to_string());
        let static_dir = env::var("STATIC_DIR").unwrap_or_else(|_| "crates/web/dist".to_string());
        let cookie_secure = env::var("COOKIE_SECURE")
            .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE"))
            .unwrap_or(false);

        Self {
            database_url,
            server_addr,
            session_ttl_hours,
            admin_session_ttl_hours,
            admin_username,
            admin_password,
            static_dir,
            cookie_secure,
        }
    }
}
