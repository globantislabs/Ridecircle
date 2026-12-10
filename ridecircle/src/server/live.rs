//! The ride WebSocket server function. Compiles for client and server; the
//! server-side room machinery lives in `super::hub`.

use dioxus::fullstack::{HeaderMap, JsonEncoding, WebSocketOptions, Websocket};
use dioxus::prelude::*;

#[cfg(feature = "server")]
use {
    super::auth::{forbidden, require_user},
    super::hub::{room_snapshot, LIVE},
    tokio::sync::broadcast,
};

use crate::domain::{ClientMsg, ServerMsg};

/// The ride room WebSocket. Query: `?ride_id`. Auth: session cookie.
/// Only ride members may connect; the room snapshot arrives on join.
#[get("/api/ride_ws?ride_id", headers: HeaderMap)]
pub async fn ride_ws(
    ride_id: i64,
    options: WebSocketOptions,
) -> Result<Websocket<ClientMsg, ServerMsg, JsonEncoding>> {
    #[cfg(feature = "server")]
    {
        let user = require_user(&headers).await?;

        let role = super::hub::member_role(ride_id, user.id)
            .await?
            .ok_or_else(|| forbidden("Join the ride before opening the live room"))?;

        // Snapshot + subscription before the upgrade so no message is lost.
        let snapshot = room_snapshot(ride_id).await?;
        let rx = LIVE.subscribe(ride_id).await;
        let me = user.id;

        Ok(options.on_upgrade(move |mut socket| async move {
            _ = socket.send(snapshot).await;

            let mut rx = rx;
            loop {
                tokio::select! {
                    incoming = socket.recv() => {
                        match incoming {
                            Ok(msg) => {
                                if !super::hub::handle_client_msg(ride_id, me, &role, msg).await {
                                    break;
                                }
                            }
                            Err(_) => {
                                LIVE.remove_member(ride_id, me).await;
                                _ = LIVE
                                    .publish(ride_id, &ServerMsg::MemberLeft { rider_id: me })
                                    .await;
                                break;
                            }
                        }
                    }
                    broadcast_msg = rx.recv() => {
                        match broadcast_msg {
                            Ok(json) => {
                                if let Ok(msg) = serde_json::from_str::<ServerMsg>(&json) {
                                    // Do not echo my own position back to me.
                                    let own_position = matches!(
                                        &msg,
                                        ServerMsg::Position { rider_id, .. } if *rider_id == me
                                    );
                                    if !own_position {
                                        _ = socket.send(msg).await;
                                    }
                                }
                            }
                            Err(broadcast::error::RecvError::Lagged(_)) => continue,
                            Err(broadcast::error::RecvError::Closed) => break,
                        }
                    }
                }
            }
        }))
    }

    #[cfg(not(feature = "server"))]
    {
        let _ = (ride_id, headers, options);
        unreachable!("websocket endpoint body is replaced by the macro on the client")
    }
}
