//! Authentication: argon2 password hashing and cookie-backed sessions.
//! Session tokens are random UUIDv4 strings stored server-side with a
//! 30-day expiry; the cookie is HttpOnly + SameSite=Lax.

use dioxus::fullstack::{HeaderMap, HttpError, ServerFnError};
use dioxus::CapturedError;
use sqlx::Row;
use uuid::Uuid;

use super::db::{user_of, DB, SqlResultExt};
use crate::domain::{UserProfile, UserRole};

/// Session lifetime in days.
const SESSION_DAYS: i64 = 30;
/// Cookie name used for the session token.
pub const SESSION_COOKIE: &str = "rc_session";

/// Hash a password with argon2id (recommended default parameters).
pub fn hash_password(password: &str) -> Result<String, ServerFnError> {
    use argon2::password_hash::{rand_core::OsRng, PasswordHasher, SaltString};
    let salt = SaltString::generate(&mut OsRng);
    let hash = argon2::Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| ServerFnError::new(format!("hash failure: {e}")))?;
    Ok(hash.to_string())
}

/// Constant-time verification of a password against a stored argon2 hash.
/// Invalid stored hashes verify as false (never panic).
pub fn verify_password(password: &str, stored: &str) -> bool {
    use argon2::password_hash::PasswordVerifier;
    let parsed = match argon2::PasswordHash::new(stored) {
        Ok(h) => h,
        Err(_) => return false,
    };
    argon2::Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// Create a fresh session row and return its token.
pub async fn create_session(user_id: i64) -> Result<String, ServerFnError> {
    let token = Uuid::new_v4().to_string();
    let expires = (chrono::Utc::now() + chrono::Duration::days(SESSION_DAYS)).to_rfc3339();
    sqlx::query("INSERT INTO sessions (token, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(&token)
        .bind(user_id)
        .bind(expires)
        .execute(&*DB)
        .await
        .sfe()?;
    Ok(token)
}

/// Delete a session by token.
pub async fn delete_session(token: &str) -> Result<(), ServerFnError> {
    sqlx::query("DELETE FROM sessions WHERE token = ?")
        .bind(token)
        .execute(&*DB)
        .await
        .sfe()?;
    Ok(())
}

/// Delete expired sessions (housekeeping; call opportunistically at login).
pub async fn purge_expired_sessions() -> Result<(), ServerFnError> {
    sqlx::query("DELETE FROM sessions WHERE expires_at < ?")
        .bind(chrono::Utc::now().to_rfc3339())
        .execute(&*DB)
        .await
        .sfe()?;
    Ok(())
}

/// The `rc_session` cookie value from request headers, if any.
pub fn session_token_from_headers(headers: &HeaderMap) -> Option<String> {
    let cookies = headers.get("cookie")?.to_str().ok()?;
    for pair in cookies.split(';') {
        let mut it = pair.trim().splitn(2, '=');
        let name = it.next()?.trim();
        if name == SESSION_COOKIE {
            return it.next().map(|v| v.trim().to_string());
        }
    }
    None
}

/// Resolve the signed-in user from request headers. `None` when anonymous
/// or the session is missing/expired.
pub async fn current_user(headers: &HeaderMap) -> Option<UserProfile> {
    let token = session_token_from_headers(headers)?;
    let row = sqlx::query(
        r#"SELECT u.* FROM sessions s
           JOIN users u ON u.id = s.user_id
           WHERE s.token = ? AND s.expires_at > ?"#,
    )
    .bind(&token)
    .bind(chrono::Utc::now().to_rfc3339())
    .fetch_optional(&*DB)
    .await
    .ok()??;
    Some(user_of(&row))
}

/// HTTP-status error helpers. `HttpError::x(...)` constructors always return
/// `Err`, so `.err().unwrap()` is infallible in practice. The helper returns
/// a `CapturedError` that still wraps the `HttpError`, so the server layer
/// can downcast it and send the real HTTP status code.
pub mod errs {
    use dioxus::fullstack::{HttpError, ServerFnError};

    fn to_sfe(r: Result<(), HttpError>) -> ServerFnError {
        // Constructors always return Err; the ServerFnError keeps the status.
        ServerFnError::from(r.err().expect("HttpError constructors always fail"))
    }
    pub fn bad_request(m: &str) -> ServerFnError {
        to_sfe(HttpError::bad_request::<()>(m))
    }
    pub fn unauthorized(m: &str) -> ServerFnError {
        to_sfe(HttpError::unauthorized::<()>(m))
    }
    pub fn forbidden(m: &str) -> ServerFnError {
        to_sfe(HttpError::forbidden::<()>(m))
    }
    pub fn not_found(m: &str) -> ServerFnError {
        to_sfe(HttpError::not_found::<()>(m))
    }
    pub fn conflict(m: &str) -> ServerFnError {
        to_sfe(HttpError::conflict::<()>(m))
    }
}

pub use errs::{bad_request, conflict, forbidden, not_found, unauthorized};

/// Resolve the user or fail with 401. Use in every authenticated endpoint.
/// Returns `ServerFnError` so the status code survives the single conversion
/// into the endpoint's `CapturedError` (double wrapping loses the code).
pub async fn require_user(headers: &HeaderMap) -> Result<UserProfile, ServerFnError> {
    match current_user(headers).await {
        Some(user) => Ok(user),
        None => Err(ServerFnError::from(
            HttpError::unauthorized::<()>("Please sign in")
                .err()
                .expect("HttpError constructors always fail"),
        )),
    }
}

/// Resolve the user and require the admin role.
pub async fn require_admin(headers: &HeaderMap) -> Result<UserProfile, ServerFnError> {
    let user = require_user(headers).await?;
    if user.role != UserRole::Admin {
        return Err(ServerFnError::from(
            HttpError::forbidden::<()>("Admin access required")
                .err()
                .expect("HttpError constructors always fail"),
        ));
    }
    Ok(user)
}

/// The Set-Cookie header value that establishes a session.
pub fn session_cookie_value(token: &str) -> String {
    format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
        SESSION_DAYS * 24 * 60 * 60
    )
}

/// The Set-Cookie header value that clears the session cookie.
pub fn clear_cookie_value() -> String {
    format!("{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
}

/// The first registered user becomes the platform admin; everyone after is
/// a rider. Returns the role to assign to a newly created user.
pub async fn role_for_new_user() -> Result<UserRole, ServerFnError> {
    let row = sqlx::query("SELECT COUNT(*) AS n FROM users")
        .fetch_one(&*DB)
        .await
        .sfe()?;
    let n: i64 = row.get("n");
    Ok(if n == 0 { UserRole::Admin } else { UserRole::Rider })
}
