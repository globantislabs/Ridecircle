//! Database access: pool construction, migrations, and row mapping helpers.
//! The pool is created once per process via `Lazy` and shared with all
//! server functions.

use dioxus::fullstack::{Lazy, ServerFnError};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions, SqliteRow},
    Row, SqlitePool,
};
use std::str::FromStr;

use crate::domain::*;

/// SQLite pool (WAL mode, foreign keys on). The database file lives next to
/// the working directory (`ridecircle.db`). Migrations run once at first use.
pub static DB: Lazy<SqlitePool> = Lazy::new(|| async {
    let options = SqliteConnectOptions::from_str("sqlite://ridecircle.db")
        .expect("valid sqlite url")
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .synchronous(sqlx::sqlite::SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(std::time::Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .expect("connect to ridecircle.db");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("run migrations");

    dioxus::Ok(pool)
});

// ------------------------------------------------------------- row helpers

pub fn user_of(row: &SqliteRow) -> UserProfile {
    let role_str: String = row.get("role");
    UserProfile {
        id: row.get("id"),
        email: row.get("email"),
        display_name: row.get("display_name"),
        role: UserRole::parse(&role_str).unwrap_or_default(),
        bio: row.get("bio"),
    }
}

pub fn ride_of(row: &SqliteRow) -> Ride {
    let status_str: String = row.get("status");
    let starts_at: String = row.get("starts_at");
    let created_at: String = row.get("created_at");
    Ride {
        id: row.get("id"),
        captain_id: row.get("captain_id"),
        title: row.get("title"),
        description: row.get("description"),
        distance_km: row.get("distance_km"),
        duration_min: row.get::<i64, _>("duration_min").max(0) as u32,
        starts_at: chrono::DateTime::parse_from_rfc3339(&starts_at)
            .map(|d| d.with_timezone(&chrono::Utc))
            .unwrap_or_default(),
        invite_code: row.get("invite_code"),
        status: RideStatus::parse(&status_str).unwrap_or_default(),
        rider_count: row.get::<i64, _>("rider_count").max(0) as u32,
        created_at: chrono::DateTime::parse_from_rfc3339(&created_at)
            .map(|d| d.with_timezone(&chrono::Utc))
            .unwrap_or_default(),
    }
}

pub fn stop_of(row: &SqliteRow) -> RideStop {
    RideStop {
        id: row.get("id"),
        ride_id: row.get("ride_id"),
        seq: row.get::<i64, _>("seq").max(0) as u32,
        name: row.get("name"),
        lat: row.get("lat"),
        lng: row.get("lng"),
    }
}

pub fn member_of(row: &SqliteRow) -> RideMember {
    let role_str: String = row.get("role");
    let joined_at: String = row.get("joined_at");
    RideMember {
        ride_id: row.get("ride_id"),
        user_id: row.get("user_id"),
        display_name: row.get("display_name"),
        role: RideRole::parse(&role_str).unwrap_or_default(),
        joined_at: chrono::DateTime::parse_from_rfc3339(&joined_at)
            .map(|d| d.with_timezone(&chrono::Utc))
            .unwrap_or_default(),
    }
}

/// Rides joined with their live member count.
pub const RIDE_SELECT: &str = r#"
    SELECT r.*,
           (SELECT COUNT(*) FROM ride_members m WHERE m.ride_id = r.id) AS rider_count
    FROM rides r
"#;

/// Map any sqlx error into a `ServerFnError` so queries can use `?`.
pub trait SqlResultExt<T> {
    fn sfe(self) -> Result<T, ServerFnError>;
}

impl<T> SqlResultExt<T> for Result<T, sqlx::Error> {
    fn sfe(self) -> Result<T, ServerFnError> {
        self.map_err(|e| ServerFnError::new(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrations_apply_and_tables_exist() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::from_str("sqlite::memory:")
                    .unwrap()
                    .create_if_missing(true),
            )
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        for table in [
            "users",
            "sessions",
            "rides",
            "ride_members",
            "ride_stops",
            "chat_messages",
            "pings",
            "sos_alerts",
            "clubs",
            "club_members",
            "bikes",
            "checklist_items",
        ] {
            let n: i64 = sqlx::query(&format!("SELECT COUNT(*) AS n FROM {table}"))
                .fetch_one(&pool)
                .await
                .unwrap()
                .get("n");
            assert_eq!(n, 0, "table {table} should exist and be empty");
        }
    }
}
