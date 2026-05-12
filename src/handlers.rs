use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Path, State},
    response::{IntoResponse, Json},
};
use futures::StreamExt;
use http::HeaderMap;
use hyper::body::Bytes;
use serde_json::to_string;
use tokio_stream::wrappers::BroadcastStream;
use uuid::Uuid;

use crate::types::{AppState, NtfyMessage};

pub async fn publish_handler(
    State(state): State<Arc<AppState>>,
    Path(topics): Path<String>,
    headers: HeaderMap,
    body: String,
) -> Json<NtfyMessage> {
    let topic = topics.split(',').next().unwrap_or(&topics).to_string();
    
    let msg = NtfyMessage {
        id: Uuid::new_v4().to_string(),
        time: chrono::Utc::now().timestamp() as u64,
        event: "message".to_string(),
        topic: topic.clone(),
        message: body,
        title: headers.get("Title").and_then(|v: &http::HeaderValue| v.to_str().ok()).map(String::from),
        priority: headers
            .get("Priority")
            .and_then(|v: &http::HeaderValue| v.to_str().ok())
            .and_then(|v: &str| v.parse().ok()),
    };

    let tx = state.get_or_create_topic(&topic);
    let _ = tx.send(Arc::new(msg.clone()));

    Json(msg)
}

pub async fn sse_handler(
    State(state): State<Arc<AppState>>,
    Path((topics,)): Path<(String,)>,
) -> impl IntoResponse {
    let topic = topics.split(',').next().unwrap_or(&topics);
    let tx = state.get_or_create_topic(topic);
    let rx = tx.subscribe();
    
    let stream = BroadcastStream::new(rx).then(|result| async move {
        match result {
            Ok(msg) => {
                if let Ok(data) = to_string(&*msg) {
                    Ok::<Bytes, std::io::Error>(Bytes::from(format!("event: message\ndata: {}\n\n", data)))
                } else {
                    Ok::<Bytes, std::io::Error>(Bytes::from(""))
                }
            }
            Err(_) => Ok::<Bytes, std::io::Error>(Bytes::from("")),
        }
    });
    
    let body = Body::from_stream(stream);
    
    ([("Content-Type", "text/event-stream")], body)
}

pub async fn json_handler(
    State(state): State<Arc<AppState>>,
    Path((topics,)): Path<(String,)>,
) -> impl IntoResponse {
    let topic = topics.split(',').next().unwrap_or(&topics);
    let tx = state.get_or_create_topic(topic);
    let rx = tx.subscribe();
    
    let stream = BroadcastStream::new(rx).then(|result| async move {
        match result {
            Ok(msg) => {
                if let Ok(json) = to_string(&*msg) {
                    Ok::<Bytes, std::io::Error>(Bytes::from(format!("{}\n", json)))
                } else {
                    Ok::<Bytes, std::io::Error>(Bytes::from(""))
                }
            }
            Err(_) => Ok::<Bytes, std::io::Error>(Bytes::from("")),
        }
    });
    
    let body = Body::from_stream(stream);
    
    ([("Content-Type", "application/json")], body)
}

pub async fn raw_handler(
    State(state): State<Arc<AppState>>,
    Path((topics,)): Path<(String,)>,
) -> impl IntoResponse {
    let topic = topics.split(',').next().unwrap_or(&topics);
    let tx = state.get_or_create_topic(topic);
    let rx = tx.subscribe();
    
    let stream = BroadcastStream::new(rx).then(|result| async move {
        match result {
            Ok(msg) => Ok::<Bytes, std::io::Error>(Bytes::from(format!("{}\n", msg.message))),
            Err(_) => Ok::<Bytes, std::io::Error>(Bytes::from("")),
        }
    });
    
    let body = Body::from_stream(stream);
    
    ([("Content-Type", "text/plain")], body)
}