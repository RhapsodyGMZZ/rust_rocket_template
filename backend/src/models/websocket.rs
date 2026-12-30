use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use rocket::tokio::sync::mpsc::{self, Receiver, Sender};
use uuid::Uuid;

/// Number of messages queued per client before new ones are dropped.
const CLIENT_CAPACITY: usize = 64;

/// Shared registry of every connected client.
#[derive(Clone, Default)]
pub struct Hub {
    clients: Arc<RwLock<HashMap<Uuid, Sender<String>>>>,
}

impl Hub {
    /// Registers a new client and returns its connection.
    pub fn join(&self) -> Connection {
        let id = Uuid::new_v4();
        let (tx, rx) = mpsc::channel(CLIENT_CAPACITY);
        self.clients.write().unwrap().insert(id, tx);

        Connection { id, rx, hub: self.clone() }
    }

    /// Sends a message to every connected client.
    pub fn broadcast(&self, text: &str) {
        for tx in self.clients.read().unwrap().values() {
            // Drops the message if the client's queue is full
            let _ = tx.try_send(text.to_owned());
        }
    }

    /// Sends a message to a single client. Returns `false` if it wasn't queued.
    pub fn send_to(&self, id: &Uuid, text: &str) -> bool {
        self.clients
            .read()
            .unwrap()
            .get(id)
            .is_some_and(|tx| tx.try_send(text.to_owned()).is_ok())
    }
}

/// A connected client, automatically unregistered when dropped.
pub struct Connection {
    pub id: Uuid,
    pub rx: Receiver<String>,
    pub hub: Hub,
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.hub.clients.write().unwrap().remove(&self.id);
    }
}