//! REST server functions: auth, rides, stops, SOS, community, garage, admin.
//! These compile for client and server — on the server the bodies run with
//! database access, on the client they become typed HTTP calls.

use chrono::{DateTime, Utc};
use dioxus::fullstack::{delete, get, post, put, HeaderMap, ServerFnError, SetCookie, SetHeader};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "server")]
use {
    super::auth::{bad_request, conflict, forbidden, not_found, unauthorized,
        clear_cookie_value, create_session, delete_session, hash_password, purge_expired_sessions,
        require_admin, require_user, role_for_new_user, session_cookie_value, session_token_from_headers,
        verify_password,
    },
    super::db::{member_of, ride_of, stop_of, user_of, DB, RIDE_SELECT, SqlResultExt},
    super::hub::{display_name, member_role, now_ms, LIVE},
    sqlx::Row,
};

use crate::domain::*;



// ================================================================= Auth

/// Register a new account and start a session. The very first account
/// becomes the platform admin (documented in the README).
#[post("/api/auth/register")]
pub async fn register(form: RegisterForm) -> Result<SetHeader<SetCookie>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let email = form.email.trim().to_string();
        let name = form.display_name.trim().to_string();
        if !valid_email(&email) {
            return Err(bad_request("Enter a valid email address"));
        }
        if !valid_display_name(&name) {
            return Err(bad_request("Name must be 2-40 characters"));
        }
        if !valid_password(&form.password) {
            return Err(bad_request("Password must be at least 8 characters"));
        }

        _ = purge_expired_sessions().await;
        let hash = hash_password(&form.password)?;
        let role = role_for_new_user().await?;

        let res = sqlx::query(
            "INSERT INTO users (email, display_name, password_hash, role) VALUES (?, ?, ?, ?)",
        )
        .bind(&email)
        .bind(&name)
        .bind(&hash)
        .bind(role.as_str())
        .execute(&*DB)
        .await
        .sfe();

        let user_id = match res {
            Ok(r) => r.last_insert_rowid(),
            Err(_) => return Err(conflict("That email is already registered")),
        };

        let token = create_session(user_id).await?;
        Ok(SetHeader::new(session_cookie_value(&token)).map_err(|e| ServerFnError::new(e.to_string()))?)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = form;
        unreachable!("handled by the macro")
    }
}

/// Sign in with email + password.
#[post("/api/auth/login")]
pub async fn login(form: LoginForm) -> Result<SetHeader<SetCookie>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let email = form.email.trim();
        let row = sqlx::query("SELECT * FROM users WHERE email = ?")
            .bind(email)
            .fetch_optional(&*DB)
            .await
            .sfe()?;
        let Some(row) = row else {
            return Err(unauthorized("Wrong email or password"));
        };
        let hash: String = row.get("password_hash");
        if !verify_password(&form.password, &hash) {
            return Err(unauthorized("Wrong email or password"));
        }
        let user_id: i64 = row.get("id");
        _ = purge_expired_sessions().await;
        let token = create_session(user_id).await?;
        Ok(SetHeader::new(session_cookie_value(&token)).map_err(|e| ServerFnError::new(e.to_string()))?)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = form;
        unreachable!("handled by the macro")
    }
}

/// Sign out: delete the session row and clear the cookie.
#[post("/api/auth/logout", headers: HeaderMap)]
pub async fn logout() -> Result<SetHeader<SetCookie>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        if let Some(token) = session_token_from_headers(&headers) {
            delete_session(&token).await?;
        }
        Ok(SetHeader::new(clear_cookie_value()).map_err(|e| ServerFnError::new(e.to_string()))?)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

/// The signed-in user's profile.
#[get("/api/auth/me", headers: HeaderMap)]
pub async fn me() -> Result<UserProfile, ServerFnError> {
    #[cfg(feature = "server")]
    {
        Ok(require_user(&headers).await?)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

// ================================================================= Rides

/// Create a ride from a plan. The captain joins automatically; distance and
/// duration are computed from the ordered waypoints.
#[post("/api/rides", headers: HeaderMap)]
pub async fn create_ride(form: NewRide) -> Result<Ride, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let title = form.title.trim().to_string();
        if !valid_title(&title) {
            return Err(bad_request("Give the ride a short title"));
        }
        if form.stops.len() < 2 {
            return Err(bad_request("A ride needs at least a start and an end point"));
        }
        for stop in &form.stops {
            if !valid_stop_name(&stop.name) || !valid_coords(stop.lat, stop.lng) {
                return Err(bad_request("Each stop needs a name and valid coordinates"));
            }
        }
        let distance = route_distance_km(&form.stops);
        let duration = estimate_duration_min(distance, form.stops.len().saturating_sub(2));

        // Invite code: generate until unique (space is 32^5 ~ 33M codes).
        let mut invite_code = String::new();
        for _ in 0..8 {
            let seed = {
                use rand::Rng;
                rand::thread_rng().gen::<u64>()
            };
            let candidate = code_from_seed(seed);
            let taken: i64 = sqlx::query("SELECT COUNT(*) AS n FROM rides WHERE invite_code = ?")
                .bind(&candidate)
                .fetch_one(&*DB)
                .await
                .sfe()?
                .get("n");
            if taken == 0 {
                invite_code = candidate;
                break;
            }
        }
        if invite_code.is_empty() {
            return Err(ServerFnError::new("Could not allocate an invite code"))?;
        }

        let mut tx = DB.begin().await.sfe()?;
        let res = sqlx::query(
            r#"INSERT INTO rides (captain_id, title, description, distance_km, duration_min, starts_at, invite_code, status, is_public)
               VALUES (?, ?, ?, ?, ?, ?, ?, 'planning', ?)"#,
        )
        .bind(user.id)
        .bind(&title)
        .bind(form.description.trim())
        .bind(distance)
        .bind(duration as i64)
        .bind(form.starts_at.to_rfc3339())
        .bind(&invite_code)
        .bind(if form.is_public { 1 } else { 0 })
        .execute(&mut *tx)
        .await
        .sfe()?;
        let ride_id = res.last_insert_rowid();

        sqlx::query("INSERT INTO ride_members (ride_id, user_id, role) VALUES (?, ?, 'captain')")
            .bind(ride_id)
            .bind(user.id)
            .execute(&mut *tx)
            .await
            .sfe()?;

        for (i, stop) in form.stops.iter().enumerate() {
            sqlx::query("INSERT INTO ride_stops (ride_id, seq, name, lat, lng) VALUES (?, ?, ?, ?, ?)")
                .bind(ride_id)
                .bind((i + 1) as i64)
                .bind(stop.name.trim())
                .bind(stop.lat)
                .bind(stop.lng)
                .execute(&mut *tx)
                .await
                .sfe()?;
        }
        tx.commit().await.sfe()?;

        Ok(load_ride(ride_id).await?.ok_or_else(|| ServerFnError::new("ride vanished"))?)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (headers, form);
        unreachable!("handled by the macro")
    }
}

/// Rides I am part of (captain or member), newest first.
#[get("/api/rides", headers: HeaderMap)]
pub async fn my_rides() -> Result<Vec<Ride>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let sql = format!(
            "{RIDE_SELECT} JOIN ride_members mm ON mm.ride_id = r.id
             WHERE mm.user_id = ? ORDER BY r.starts_at DESC LIMIT 50"
        );
        let rows = sqlx::query(&sql).bind(user.id).fetch_all(&*DB).await.sfe()?;
        Ok(rows.iter().map(ride_of).collect())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

/// Upcoming public rides, most recent first.
#[get("/api/rides/public")]
pub async fn public_rides() -> Result<Vec<Ride>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let sql = format!(
            "{RIDE_SELECT} WHERE r.is_public = 1 AND r.status IN ('planning', 'scheduled')
             ORDER BY r.starts_at ASC LIMIT 20"
        );
        let rows = sqlx::query(&sql).fetch_all(&*DB).await.sfe()?;
        Ok(rows.iter().map(ride_of).collect())
    }

    #[cfg(not(feature = "server"))]
    {
        unreachable!("handled by the macro")
    }
}

/// Full ride detail for the detail screen.
#[get("/api/rides/{id}", headers: HeaderMap)]
pub async fn get_ride(id: i64) -> Result<RideDetail, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let ride = load_ride(id)
            .await?
            .ok_or_else(|| not_found("Ride not found"))?;

        // Non-members see only public rides (title/status/route), never the
        // member list; members get everything.
        let my_role = member_role(id, user.id).await?;
        let stops = load_stops(id).await?;
        let members = if my_role.is_some() {
            load_members(id).await?
        } else {
            Vec::new()
        };
        Ok(RideDetail {
            ride,
            stops,
            members,
            my_role,
            is_captain: my_role == Some(RideRole::Captain),
        })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers);
        unreachable!("handled by the macro")
    }
}

/// Join a ride by invite code (accepts with or without the RC- prefix).
#[post("/api/rides/join", headers: HeaderMap)]
pub async fn join_ride(form: JoinForm) -> Result<Ride, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let code = normalize_code(&form.code)
            .ok_or_else(|| bad_request("That invite code does not look right"))?;

        let ride_row = sqlx::query("SELECT id, status FROM rides WHERE invite_code = ?")
            .bind(&code)
            .fetch_optional(&*DB)
            .await
            .sfe()?;
        let Some(ride_row) = ride_row else {
            return Err(not_found("No ride with that invite code"));
        };
        let ride_id: i64 = ride_row.get("id");
        let status: String = ride_row.get("status");
        let status = RideStatus::parse(&status).unwrap_or_default();
        if !status.is_joinable() {
            return Err(conflict("This ride is no longer accepting riders"));
        }

        let existing = member_role(ride_id, user.id).await?;
        if existing.is_none() {
            // Rate limit: at most 10 joins per user per hour.
            let recent: i64 = sqlx::query(
                r#"SELECT COUNT(*) AS n FROM ride_members
                   WHERE user_id = ? AND joined_at > ?"#,
            )
            .bind(user.id)
            .bind((Utc::now() - chrono::Duration::hours(1)).to_rfc3339())
            .fetch_one(&*DB)
            .await
            .sfe()?
            .get("n");
            if recent >= 10 {
                return Err(conflict("Too many rides joined recently, try again later"));
            }
            sqlx::query("INSERT INTO ride_members (ride_id, user_id, role) VALUES (?, ?, 'rider')")
                .bind(ride_id)
                .bind(user.id)
                .execute(&*DB)
                .await
                .sfe()?;
        }
        Ok(load_ride(ride_id).await?.ok_or_else(|| ServerFnError::new("ride vanished"))?)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (headers, form);
        unreachable!("handled by the macro")
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JoinForm {
    pub code: String,
}

/// Leave a ride. The captain cannot leave their own ride.
#[post("/api/rides/{id}/leave", headers: HeaderMap)]
pub async fn leave_ride(id: i64) -> Result<(), ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let role = member_role(id, user.id)
            .await?
            .ok_or_else(|| not_found("You are not part of this ride"))?;
        if role == RideRole::Captain {
            return Err(conflict("Captains cannot leave their own ride"));
        }
        sqlx::query("DELETE FROM ride_members WHERE ride_id = ? AND user_id = ?")
            .bind(id)
            .bind(user.id)
            .execute(&*DB)
            .await
            .sfe()?;
        Ok(())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers);
        unreachable!("handled by the macro")
    }
}

/// Add a waypoint (captain only). Route metrics are recomputed.
#[post("/api/rides/{id}/stops", headers: HeaderMap)]
pub async fn add_stop(id: i64, stop: NewStop) -> Result<RideStop, ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_captain(id, &headers).await?;
        if !valid_stop_name(&stop.name) || !valid_coords(stop.lat, stop.lng) {
            return Err(bad_request("Stop needs a name and valid coordinates"));
        }
        let stops = load_stops(id).await?;
        if stops.len() >= 24 {
            return Err(conflict("A ride supports at most 24 stops"));
        }
        let seq = stops.iter().map(|s| s.seq).max().unwrap_or(0) + 1;
        let res = sqlx::query("INSERT INTO ride_stops (ride_id, seq, name, lat, lng) VALUES (?, ?, ?, ?, ?)")
            .bind(id)
            .bind(seq as i64)
            .bind(stop.name.trim())
            .bind(stop.lat)
            .bind(stop.lng)
            .execute(&*DB)
            .await
            .sfe()?;
        recompute_ride_metrics(id).await?;
        Ok(RideStop {
            id: res.last_insert_rowid(),
            ride_id: id,
            seq,
            name: stop.name.trim().to_string(),
            lat: stop.lat,
            lng: stop.lng,
        })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers, stop);
        unreachable!("handled by the macro")
    }
}

/// Remove a waypoint by id (captain only).
#[delete("/api/rides/{id}/stops/{stop_id}", headers: HeaderMap)]
pub async fn remove_stop(id: i64, stop_id: i64) -> Result<(), ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_captain(id, &headers).await?;
        sqlx::query("DELETE FROM ride_stops WHERE id = ? AND ride_id = ?")
            .bind(stop_id)
            .bind(id)
            .execute(&*DB)
            .await
            .sfe()?;
        let mut stops = load_stops(id).await?;
        resequence(&mut stops);
        for s in &stops {
            sqlx::query("UPDATE ride_stops SET seq = ? WHERE id = ?")
                .bind(s.seq as i64)
                .bind(s.id)
                .execute(&*DB)
                .await
                .sfe()?;
        }
        recompute_ride_metrics(id).await?;
        Ok(())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, stop_id, headers);
        unreachable!("handled by the macro")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StatusForm {
    pub status: RideStatus,
}

/// Move the ride through its lifecycle (captain only).
#[post("/api/rides/{id}/status", headers: HeaderMap)]
pub async fn set_ride_status(id: i64, form: StatusForm) -> Result<Ride, ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_captain(id, &headers).await?;
        let current = load_ride(id)
            .await?
            .ok_or_else(|| not_found("Ride not found"))?
            .status;
        if !current.can_transition_to(form.status) {
            return Err(conflict("That status change is not allowed"));
        }
        sqlx::query("UPDATE rides SET status = ? WHERE id = ?")
            .bind(form.status.as_str())
            .bind(id)
            .execute(&*DB)
            .await
            .sfe()?;
        Ok(load_ride(id).await?.ok_or_else(|| ServerFnError::new("ride vanished"))?)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers, form);
        unreachable!("handled by the macro")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoleForm {
    pub user_id: i64,
    pub role: RideRole,
}

/// Assign a formation role to a member (captain only; captain role itself
/// is fixed to the ride creator).
#[post("/api/rides/{id}/roles", headers: HeaderMap)]
pub async fn set_member_role(id: i64, form: RoleForm) -> Result<(), ServerFnError> {
    #[cfg(feature = "server")]
    {
        let captain = require_captain(id, &headers).await?;
        if form.user_id == captain.id {
            return Err(conflict("The captain role belongs to the ride creator"));
        }
        if form.role == RideRole::Captain {
            return Err(conflict("There can only be one captain"));
        }
        let is_member = member_role(id, form.user_id).await?.is_some();
        if !is_member {
            return Err(not_found("That rider has not joined this ride"));
        }
        sqlx::query("UPDATE ride_members SET role = ? WHERE ride_id = ? AND user_id = ?")
            .bind(form.role.as_str())
            .bind(id)
            .bind(form.user_id)
            .execute(&*DB)
            .await
            .sfe()?;
        Ok(())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers, form);
        unreachable!("handled by the macro")
    }
}

// ================================================================= SOS

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SosForm {
    pub note: String,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
}

/// Raise an SOS over REST (works even when the WebSocket is unavailable;
/// live members are still notified through the room hub).
#[post("/api/rides/{id}/sos", headers: HeaderMap)]
pub async fn raise_sos(id: i64, form: SosForm) -> Result<SosAlert, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        member_role(id, user.id)
            .await?
            .ok_or_else(|| forbidden("Join the ride before raising an SOS"))?;
        if !valid_sos_note(&form.note) {
            return Err(bad_request("SOS note too long"));
        }
        let (lat, lng) = match (form.lat, form.lng) {
            (Some(a), Some(b)) if valid_coords(a, b) => (Some(a), Some(b)),
            _ => (None, None),
        };
        let res = sqlx::query(
            "INSERT INTO sos_alerts (ride_id, user_id, note, lat, lng) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(user.id)
        .bind(form.note.trim())
        .bind(lat)
        .bind(lng)
        .execute(&*DB)
        .await
        .sfe()?;
        let alert = SosAlert {
            id: res.last_insert_rowid(),
            ride_id: id,
            rider_id: user.id,
            name: user.display_name,
            note: form.note.trim().to_string(),
            lat,
            lng,
            at_ms: now_ms(),
        };
        LIVE.publish(id, &ServerMsg::Sos { alert: alert.clone() }).await;
        Ok(alert)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers, form);
        unreachable!("handled by the macro")
    }
}

/// SOS history for a ride (members only), open alerts first.
#[get("/api/rides/{id}/sos", headers: HeaderMap)]
pub async fn ride_sos(id: i64) -> Result<Vec<SosAlert>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        member_role(id, user.id)
            .await?
            .ok_or_else(|| forbidden("Members only"))?;
        Ok(load_sos(id).await?)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers);
        unreachable!("handled by the macro")
    }
}

#[post("/api/sos/{id}/resolve", headers: HeaderMap)]
pub async fn resolve_sos(id: i64) -> Result<(), ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let row = sqlx::query("SELECT ride_id FROM sos_alerts WHERE id = ?")
            .bind(id)
            .fetch_optional(&*DB)
            .await
            .sfe()?;
        let Some(row) = row else {
            return Err(not_found("Alert not found"));
        };
        let ride_id: i64 = row.get("ride_id");
        let captain = member_role(ride_id, user.id).await? == Some(RideRole::Captain);
        if !captain && user.role != UserRole::Admin {
            return Err(forbidden("Only the captain or an admin can resolve alerts"));
        }
        sqlx::query("UPDATE sos_alerts SET resolved = 1, resolved_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339())
            .bind(id)
            .execute(&*DB)
            .await
            .sfe()?;
        Ok(())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers);
        unreachable!("handled by the macro")
    }
}

// ================================================================= History

/// Last 100 chat lines for a ride (members only).
#[get("/api/rides/{id}/chat", headers: HeaderMap)]
pub async fn ride_chat(id: i64) -> Result<Vec<ChatMessage>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        member_role(id, user.id)
            .await?
            .ok_or_else(|| forbidden("Members only"))?;
        let rows = sqlx::query(
            r#"SELECT c.id, c.user_id, c.body, c.created_at
               FROM chat_messages c WHERE c.ride_id = ?
               ORDER BY c.id DESC LIMIT 100"#,
        )
        .bind(id)
        .fetch_all(&*DB)
        .await
        .sfe()?;
        let mut msgs: Vec<ChatMessage> = rows
            .iter()
            .map(|row| {
                let created: String = row.get("created_at");
                ChatMessage {
                    id: row.get("id"),
                    rider_id: row.get("user_id"),
                    name: String::new(), // filled below
                    body: row.get("body"),
                    at_ms: DateTime::parse_from_rfc3339(&created)
                        .map(|d| d.timestamp_millis())
                        .unwrap_or(0),
                }
            })
            .collect();
        // Resolve names in a second pass (small N, keeps the query simple).
        for m in &mut msgs {
            m.name = display_name(m.rider_id).await;
        }
        msgs.reverse();
        Ok(msgs)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers);
        unreachable!("handled by the macro")
    }
}

/// Last 50 pings for a ride (members only).
#[get("/api/rides/{id}/pings", headers: HeaderMap)]
pub async fn ride_pings(id: i64) -> Result<Vec<PingEvent>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        member_role(id, user.id)
            .await?
            .ok_or_else(|| forbidden("Members only"))?;
        let rows = sqlx::query(
            r#"SELECT p.id, p.user_id, p.kind, p.created_at
               FROM pings p WHERE p.ride_id = ?
               ORDER BY p.id DESC LIMIT 50"#,
        )
        .bind(id)
        .fetch_all(&*DB)
        .await
        .sfe()?;
        let mut events: Vec<PingEvent> = rows
            .iter()
            .map(|row| {
                let created: String = row.get("created_at");
                let kind_str: String = row.get("kind");
                PingEvent {
                    id: row.get("id"),
                    ride_id: id,
                    user_id: row.get("user_id"),
                    name: String::new(),
                    kind: PingKind::parse(&kind_str).unwrap_or(PingKind::Stop),
                    at_ms: DateTime::parse_from_rfc3339(&created)
                        .map(|d| d.timestamp_millis())
                        .unwrap_or(0),
                }
            })
            .collect();
        for e in &mut events {
            e.name = display_name(e.user_id).await;
        }
        Ok(events)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers);
        unreachable!("handled by the macro")
    }
}

// ================================================================= Community

/// Clubs with membership flags for the caller.
#[get("/api/clubs", headers: HeaderMap)]
pub async fn list_clubs() -> Result<Vec<Club>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let rows = sqlx::query(
            r#"SELECT c.id, c.name, c.description,
                      (SELECT COUNT(*) FROM club_members cm WHERE cm.club_id = c.id) AS member_count,
                      EXISTS(SELECT 1 FROM club_members cm2 WHERE cm2.club_id = c.id AND cm2.user_id = ?) AS is_member
               FROM clubs c ORDER BY member_count DESC, c.name"#,
        )
        .bind(user.id)
        .fetch_all(&*DB)
        .await
        .sfe()?;
        Ok(rows
            .iter()
            .map(|row| Club {
                id: row.get("id"),
                name: row.get("name"),
                description: row.get("description"),
                member_count: row.get::<i64, _>("member_count").max(0) as u32,
                is_member: row.get::<i64, _>("is_member") != 0,
            })
            .collect())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NewClubForm {
    pub name: String,
    pub description: String,
}

/// Create a club. The creator becomes its first member.
#[post("/api/clubs/new", headers: HeaderMap)]
pub async fn create_club(form: NewClubForm) -> Result<Club, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let name = form.name.trim().to_string();
        if !valid_club_name(&name) {
            return Err(bad_request("Club names are 3-50 characters"));
        }
        let res = sqlx::query("INSERT INTO clubs (name, description) VALUES (?, ?)")
            .bind(&name)
            .bind(form.description.trim())
            .execute(&*DB)
            .await
            .sfe();
        let club_id = match res {
            Ok(r) => r.last_insert_rowid(),
            Err(_) => return Err(conflict("A club with that name already exists")),
        };
        sqlx::query("INSERT OR IGNORE INTO club_members (club_id, user_id) VALUES (?, ?)")
            .bind(club_id)
            .bind(user.id)
            .execute(&*DB)
            .await
            .sfe()?;
        Ok(Club {
            id: club_id,
            name,
            description: form.description.trim().to_string(),
            member_count: 1,
            is_member: true,
        })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = form;
        unreachable!("handled by the macro")
    }
}

/// Join or leave a club (idempotent toggle).
#[post("/api/clubs/{id}/toggle", headers: HeaderMap)]
pub async fn toggle_club(id: i64) -> Result<Club, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let club_row = sqlx::query("SELECT id, name, description FROM clubs WHERE id = ?")
            .bind(id)
            .fetch_optional(&*DB)
            .await
            .sfe()?;
        let Some(club_row) = club_row else {
            return Err(not_found("Club not found"));
        };
        let member: i64 = sqlx::query("SELECT COUNT(*) AS n FROM club_members WHERE club_id = ? AND user_id = ?")
            .bind(id)
            .bind(user.id)
            .fetch_one(&*DB)
            .await
            .sfe()?
            .get("n");
        if member == 0 {
            sqlx::query("INSERT OR IGNORE INTO club_members (club_id, user_id) VALUES (?, ?)")
                .bind(id)
                .bind(user.id)
                .execute(&*DB)
                .await
                .sfe()?;
        } else {
            sqlx::query("DELETE FROM club_members WHERE club_id = ? AND user_id = ?")
                .bind(id)
                .bind(user.id)
                .execute(&*DB)
                .await
                .sfe()?;
        }
        let count: i64 = sqlx::query("SELECT COUNT(*) AS n FROM club_members WHERE club_id = ?")
            .bind(id)
            .fetch_one(&*DB)
            .await
            .sfe()?
            .get("n");
        Ok(Club {
            id,
            name: club_row.get("name"),
            description: club_row.get("description"),
            member_count: count.max(0) as u32,
            is_member: member == 0,
        })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (id, headers);
        unreachable!("handled by the macro")
    }
}

// ================================================================= Garage

/// The caller's bike profile (created lazily).
#[get("/api/garage/bike", headers: HeaderMap)]
pub async fn get_bike() -> Result<Bike, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let row = sqlx::query("SELECT * FROM bikes WHERE user_id = ?")
            .bind(user.id)
            .fetch_optional(&*DB)
            .await
            .sfe()?;
        Ok(match row {
            Some(row) => Bike {
                user_id: user.id,
                nickname: row.get("nickname"),
                make_model: row.get("make_model"),
                odometer_km: row.get::<i64, _>("odometer_km").max(0) as u32,
                plate: row.get("plate"),
            },
            None => Bike {
                user_id: user.id,
                nickname: String::new(),
                make_model: String::new(),
                odometer_km: 0,
                plate: String::new(),
            },
        })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

/// Save the bike profile.
#[put("/api/garage/bike", headers: HeaderMap)]
pub async fn save_bike(bike: Bike) -> Result<Bike, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        if bike.nickname.chars().count() > 40 || bike.make_model.chars().count() > 60 || bike.plate.chars().count() > 20
        {
            return Err(bad_request("Bike fields are too long"));
        }
        if !valid_odometer(bike.odometer_km) {
            return Err(bad_request("Odometer value looks wrong"));
        }
        sqlx::query(
            r#"INSERT INTO bikes (user_id, nickname, make_model, odometer_km, plate)
               VALUES (?, ?, ?, ?, ?)
               ON CONFLICT(user_id) DO UPDATE SET
                 nickname = excluded.nickname,
                 make_model = excluded.make_model,
                 odometer_km = excluded.odometer_km,
                 plate = excluded.plate"#,
        )
        .bind(user.id)
        .bind(bike.nickname.trim())
        .bind(bike.make_model.trim())
        .bind(bike.odometer_km as i64)
        .bind(bike.plate.trim())
        .execute(&*DB)
        .await
        .sfe()?;
        Ok(Bike {
            user_id: user.id,
            nickname: bike.nickname.trim().to_string(),
            make_model: bike.make_model.trim().to_string(),
            odometer_km: bike.odometer_km,
            plate: bike.plate.trim().to_string(),
        })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (headers, bike);
        unreachable!("handled by the macro")
    }
}

/// The caller's checklist, undone items first.
#[get("/api/garage/checklist", headers: HeaderMap)]
pub async fn get_checklist() -> Result<Vec<ChecklistItem>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let rows = sqlx::query(
            "SELECT id, user_id, label, done FROM checklist_items WHERE user_id = ? ORDER BY done, id",
        )
        .bind(user.id)
        .fetch_all(&*DB)
        .await
        .sfe()?;
        Ok(rows
            .iter()
            .map(|row| ChecklistItem {
                id: row.get("id"),
                user_id: row.get("user_id"),
                label: row.get("label"),
                done: row.get::<i64, _>("done") != 0,
            })
            .collect())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NewChecklistItem {
    pub label: String,
}

/// Add a checklist line (max 30 lines per rider).
#[post("/api/garage/checklist", headers: HeaderMap)]
pub async fn add_checklist_item(form: NewChecklistItem) -> Result<ChecklistItem, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        if !valid_checklist_label(&form.label) {
            return Err(bad_request("Checklist items must be 1-60 characters"));
        }
        let count: i64 = sqlx::query("SELECT COUNT(*) AS n FROM checklist_items WHERE user_id = ?")
            .bind(user.id)
            .fetch_one(&*DB)
            .await
            .sfe()?
            .get("n");
        if count >= 30 {
            return Err(conflict("Checklist is full (30 items)"));
        }
        let res = sqlx::query("INSERT INTO checklist_items (user_id, label) VALUES (?, ?)")
            .bind(user.id)
            .bind(form.label.trim())
            .execute(&*DB)
            .await
            .sfe()?;
        Ok(ChecklistItem {
            id: res.last_insert_rowid(),
            user_id: user.id,
            label: form.label.trim().to_string(),
            done: false,
        })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (headers, form);
        unreachable!("handled by the macro")
    }
}

/// Toggle a checklist line.
#[post("/api/garage/checklist/{item_id}/toggle", headers: HeaderMap)]
pub async fn toggle_checklist_item(item_id: i64) -> Result<ChecklistItem, ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        let res = sqlx::query(
            "UPDATE checklist_items SET done = 1 - done WHERE id = ? AND user_id = ? RETURNING id, user_id, label, done",
        )
        .bind(item_id)
        .bind(user.id)
        .fetch_optional(&*DB)
        .await
        .sfe()?;
        let Some(row) = res else {
            return Err(not_found("Checklist item not found"));
        };
        Ok(ChecklistItem {
            id: row.get("id"),
            user_id: row.get("user_id"),
            label: row.get("label"),
            done: row.get::<i64, _>("done") != 0,
        })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (item_id, headers);
        unreachable!("handled by the macro")
    }
}

/// Delete a checklist line.
#[delete("/api/garage/checklist/{item_id}", headers: HeaderMap)]
pub async fn delete_checklist_item(item_id: i64) -> Result<(), ServerFnError> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;
        sqlx::query("DELETE FROM checklist_items WHERE id = ? AND user_id = ?")
            .bind(item_id)
            .bind(user.id)
            .execute(&*DB)
            .await
            .sfe()?;
        Ok(())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (item_id, headers);
        unreachable!("handled by the macro")
    }
}

// ================================================================= Admin

/// Platform stats for the admin dashboard.
#[get("/api/admin/stats", headers: HeaderMap)]
pub async fn admin_stats() -> Result<AdminStats, ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_admin(&headers).await?;
        async fn count(sql: &str) -> u32 {
            sqlx::query(sql)
                .fetch_one(&*DB)
                .await
                .sfe()
                .map(|row| row.get::<i64, _>("n").max(0) as u32)
                .unwrap_or(0)
        }
        let users = count("SELECT COUNT(*) AS n FROM users").await;
        let rides = count("SELECT COUNT(*) AS n FROM rides").await;
        let live_rides = count("SELECT COUNT(*) AS n FROM rides WHERE status = 'live'").await;
        let open_sos = count("SELECT COUNT(*) AS n FROM sos_alerts WHERE resolved = 0").await;
        let clubs = count("SELECT COUNT(*) AS n FROM clubs").await;
        let connected_riders = LIVE.admin_room_summary().await.iter().map(|(_, c)| *c as u32).sum();
        Ok(AdminStats { users, rides, live_rides, connected_riders, open_sos, clubs })
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

/// Every ride, newest first (admin view).
#[get("/api/admin/rides", headers: HeaderMap)]
pub async fn admin_rides() -> Result<Vec<Ride>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_admin(&headers).await?;
        let sql = format!("{RIDE_SELECT} ORDER BY r.created_at DESC LIMIT 100");
        let rows = sqlx::query(&sql).fetch_all(&*DB).await.sfe()?;
        Ok(rows.iter().map(ride_of).collect())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

/// Live rides with connected-rider counts (admin view).
#[get("/api/admin/live", headers: HeaderMap)]
pub async fn admin_live_rides() -> Result<Vec<AdminLiveRide>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_admin(&headers).await?;
        let summary = LIVE.admin_room_summary().await;
        let mut out = Vec::new();
        for (ride_id, connected) in summary {
            if let Some(ride) = load_ride(ride_id).await? {
                out.push(AdminLiveRide { ride, connected: connected as u32 });
            }
        }
        out.sort_by_key(|room| std::cmp::Reverse(room.ride.id));
        Ok(out)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

/// The SOS queue: open alerts first, then recently resolved (admin view).
#[get("/api/admin/sos", headers: HeaderMap)]
pub async fn admin_sos_queue() -> Result<Vec<SosAlert>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_admin(&headers).await?;
        let rows = sqlx::query(
            r#"SELECT id, ride_id, user_id, note, lat, lng, created_at FROM sos_alerts
               ORDER BY resolved ASC, id DESC LIMIT 100"#,
        )
        .fetch_all(&*DB)
        .await
        .sfe()?;
        let mut alerts: Vec<SosAlert> = rows
            .iter()
            .map(|row| {
                let created: String = row.get("created_at");
                SosAlert {
                    id: row.get("id"),
                    ride_id: row.get("ride_id"),
                    rider_id: row.get("user_id"),
                    name: String::new(),
                    note: row.get("note"),
                    lat: row.get::<Option<f64>, _>("lat"),
                    lng: row.get::<Option<f64>, _>("lng"),
                    at_ms: DateTime::parse_from_rfc3339(&created)
                        .map(|d| d.timestamp_millis())
                        .unwrap_or(0),
                }
            })
            .collect();
        for a in &mut alerts {
            a.name = display_name(a.rider_id).await;
        }
        Ok(alerts)
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

/// Resolve an SOS alert (admin).
#[post("/api/admin/sos/{alert_id}/resolve", headers: HeaderMap)]
pub async fn admin_resolve_sos(alert_id: i64) -> Result<(), ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_admin(&headers).await?;
        let res = sqlx::query("UPDATE sos_alerts SET resolved = 1, resolved_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339())
            .bind(alert_id)
            .execute(&*DB)
            .await
            .sfe()?;
        if res.rows_affected() == 0 {
            return Err(not_found("Alert not found"));
        }
        Ok(())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (alert_id, headers);
        unreachable!("handled by the macro")
    }
}

/// Force-finish a ride (admin): live -> completed.
#[post("/api/admin/rides/{ride_id}/force_end", headers: HeaderMap)]
pub async fn admin_force_end_ride(ride_id: i64) -> Result<(), ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_admin(&headers).await?;
        let res =
            sqlx::query("UPDATE rides SET status = 'completed' WHERE id = ? AND status = 'live'")
                .bind(ride_id)
                .execute(&*DB)
                .await
                .sfe()?;
        if res.rows_affected() == 0 {
            return Err(conflict("Only live rides can be force-finished"));
        }
        Ok(())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (ride_id, headers);
        unreachable!("handled by the macro")
    }
}

/// All users (admin view).
#[get("/api/admin/users", headers: HeaderMap)]
pub async fn admin_users() -> Result<Vec<UserProfile>, ServerFnError> {
    #[cfg(feature = "server")]
    {
        require_admin(&headers).await?;
        let rows = sqlx::query("SELECT * FROM users ORDER BY id").fetch_all(&*DB).await.sfe()?;
        Ok(rows.iter().map(user_of).collect())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = headers;
        unreachable!("handled by the macro")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AdminRoleForm {
    pub role: UserRole,
}

/// Change a user's platform role (admin).
#[post("/api/admin/users/{user_id}/role", headers: HeaderMap)]
pub async fn admin_set_user_role(user_id: i64, form: AdminRoleForm) -> Result<(), ServerFnError> {
    #[cfg(feature = "server")]
    {
        let admin = require_admin(&headers).await?;
        if admin.id == user_id {
            return Err(conflict("Admins cannot change their own role"));
        }
        let res = sqlx::query("UPDATE users SET role = ? WHERE id = ?")
            .bind(form.role.as_str())
            .bind(user_id)
            .execute(&*DB)
            .await
            .sfe()?;
        if res.rows_affected() == 0 {
            return Err(not_found("User not found"));
        }
        Ok(())
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (user_id, headers, form);
        unreachable!("handled by the macro")
    }
}

// ================================================================= helpers
// Server-only query helpers used by the endpoints above.

#[cfg(feature = "server")]
pub async fn load_ride(id: i64) -> Result<Option<Ride>, ServerFnError> {
    let sql = format!("{RIDE_SELECT} WHERE r.id = ?");
    let row = sqlx::query(&sql).bind(id).fetch_optional(&*DB).await.sfe()?;
    Ok(row.map(|r| ride_of(&r)))
}

#[cfg(feature = "server")]
pub async fn load_stops(ride_id: i64) -> Result<Vec<RideStop>, ServerFnError> {
    let rows = sqlx::query("SELECT * FROM ride_stops WHERE ride_id = ? ORDER BY seq")
        .bind(ride_id)
        .fetch_all(&*DB)
        .await
        .sfe()?;
    Ok(rows.iter().map(stop_of).collect())
}

#[cfg(feature = "server")]
pub async fn load_members(ride_id: i64) -> Result<Vec<RideMember>, ServerFnError> {
    let rows = sqlx::query(
        r#"SELECT rm.*, u.display_name FROM ride_members rm
           JOIN users u ON u.id = rm.user_id
           WHERE rm.ride_id = ? ORDER BY rm.joined_at"#,
    )
    .bind(ride_id)
    .fetch_all(&*DB)
    .await
    .sfe()?;
    Ok(rows.iter().map(member_of).collect())
}

#[cfg(feature = "server")]
pub async fn load_sos(ride_id: i64) -> Result<Vec<SosAlert>, ServerFnError> {
    let rows = sqlx::query(
        r#"SELECT id, ride_id, user_id, note, lat, lng, created_at FROM sos_alerts
           WHERE ride_id = ? ORDER BY resolved ASC, id DESC LIMIT 50"#,
    )
    .bind(ride_id)
    .fetch_all(&*DB)
    .await
    .sfe()?;
    let mut alerts: Vec<SosAlert> = rows
        .iter()
        .map(|row| {
            let created: String = row.get("created_at");
            SosAlert {
                id: row.get("id"),
                ride_id,
                rider_id: row.get("user_id"),
                name: String::new(),
                note: row.get("note"),
                lat: row.get::<Option<f64>, _>("lat"),
                lng: row.get::<Option<f64>, _>("lng"),
                at_ms: DateTime::parse_from_rfc3339(&created)
                    .map(|d| d.timestamp_millis())
                    .unwrap_or(0),
            }
        })
        .collect();
    for a in &mut alerts {
        a.name = display_name(a.rider_id).await;
    }
    Ok(alerts)
}

/// Require the caller to be the ride's captain.
#[cfg(feature = "server")]
async fn require_captain(ride_id: i64, headers: &HeaderMap) -> Result<UserProfile, ServerFnError> {
    let user = require_user(headers).await?;
    if member_role(ride_id, user.id).await? != Some(RideRole::Captain) {
        return Err(forbidden("Only the captain can do that"));
    }
    Ok(user)
}

/// Recompute distance/duration from the persisted stops (after stop edits).
#[cfg(feature = "server")]
async fn recompute_ride_metrics(ride_id: i64) -> Result<(), ServerFnError> {
    let rows = sqlx::query("SELECT name, lat, lng FROM ride_stops WHERE ride_id = ? ORDER BY seq")
        .bind(ride_id)
        .fetch_all(&*DB)
        .await
        .sfe()?;
    let stops: Vec<NewStop> = rows
        .iter()
        .map(|row| NewStop {
            name: row.get("name"),
            lat: row.get("lat"),
            lng: row.get("lng"),
        })
        .collect();
    let distance = route_distance_km(&stops);
    let duration = estimate_duration_min(distance, stops.len().saturating_sub(2));
    sqlx::query("UPDATE rides SET distance_km = ?, duration_min = ? WHERE id = ?")
        .bind(distance)
        .bind(duration as i64)
        .bind(ride_id)
        .execute(&*DB)
        .await
        .sfe()?;
    Ok(())
}
