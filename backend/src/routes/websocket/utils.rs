use rocket::{
    futures::{SinkExt, StreamExt},
    tokio::select,
    Shutdown,
};
use ws::{result::Result, stream::DuplexStream, Message};

use crate::models::websocket::Connection;

/// Handles a single client until it disconnects or the server shuts down.
pub async fn handle_connection(
    mut stream: DuplexStream,
    mut conn: Connection,
    mut shutdown: Shutdown,
) -> Result<()> {
    loop {
        select! {
            // Client -> server
            incoming = stream.next() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    conn.hub.broadcast(&format!("{}: {}", conn.id, text));
                }
                Some(Ok(Message::Close(_))) | None => break,
                Some(Ok(_)) => {} // Ignore binary, ping and pong messages
                Some(Err(e)) => return Err(e),
            },

            // Server -> client
            outgoing = conn.rx.recv() => match outgoing {
                Some(text) => stream.send(Message::Text(text.into())).await?,
                None => break,
            },

            // Graceful shutdown
            _ = &mut shutdown => break,
        }
    }

    Ok(())
}