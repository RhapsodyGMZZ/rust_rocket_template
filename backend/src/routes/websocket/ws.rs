use rocket::{Shutdown, State, get};
use ws::{Channel, WebSocket};

use super::utils::handle_connection;
use crate::models::websocket::Hub;

/// Upgrades the HTTP request to a WebSocket connection.
#[get("/ws")]
pub fn ws_upgrade(ws: WebSocket, hub: &State<Hub>, shutdown: Shutdown) -> Channel<'static> {
    let conn = hub.join();
    ws.channel(move |stream| Box::pin(handle_connection(stream, conn, shutdown)))
}
