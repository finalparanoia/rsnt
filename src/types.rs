use std::sync::Arc;

use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NtfyMessage {
    pub id: String,
    pub time: u64,
    pub event: String,
    pub topic: String,
    pub message: String,
    pub title: Option<String>,
    pub priority: Option<u32>,
}

pub struct AppState {
    pub topics: DashMap<String, broadcast::Sender<Arc<NtfyMessage>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            topics: DashMap::new(),
        }
    }

    pub fn get_or_create_topic(&self, topic: &str) -> broadcast::Sender<Arc<NtfyMessage>> {
        self.topics
            .entry(topic.to_string())
            .or_insert_with(|| broadcast::channel(100).0)
            .clone()
    }
}