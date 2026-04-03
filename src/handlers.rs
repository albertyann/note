use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    db::Database,
    models::{ApiResponse, CreateMessageRequest, Message},
};

pub type AppState = Arc<Database>;

pub async fn get_messages(
    State(db): State<AppState>,
) -> Json<ApiResponse<Vec<Message>>> {
    match db.get_all_messages().await {
        Ok(messages) => Json(ApiResponse::success(messages)),
        Err(e) => {
            eprintln!("Error fetching messages: {}", e);
            Json(ApiResponse::error("Failed to fetch messages".to_string()))
        }
    }
}

pub async fn create_message(
    State(db): State<AppState>,
    Json(request): Json<CreateMessageRequest>,
) -> (StatusCode, Json<ApiResponse<Message>>) {
    let content = request.content.trim();

    if content.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::error("Content cannot be empty".to_string())),
        );
    }

    let id = Uuid::new_v4().to_string();

    match db.create_message(&id, content).await {
        Ok(message) => (StatusCode::CREATED, Json(ApiResponse::success(message))),
        Err(e) => {
            eprintln!("Error creating message: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error("Failed to create message".to_string())),
            )
        }
    }
}

pub async fn delete_message(
    State(db): State<AppState>,
    Path(id): Path<String>,
) -> (StatusCode, Json<ApiResponse<()>>) {
    match db.delete_message(&id).await {
        Ok(true) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Message not found".to_string())),
        ),
        Err(e) => {
            eprintln!("Error deleting message: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error("Failed to delete message".to_string())),
            )
        }
    }
}

pub async fn delete_all_messages(
    State(db): State<AppState>,
) -> (StatusCode, Json<ApiResponse<u64>>) {
    match db.delete_all_messages().await {
        Ok(count) => (StatusCode::OK, Json(ApiResponse::success(count))),
        Err(e) => {
            eprintln!("Error deleting all messages: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error("Failed to delete messages".to_string())),
            )
        }
    }
}
