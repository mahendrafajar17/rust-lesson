use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
};
use futures_util::stream::TryStreamExt;
use serde_json::{json, Value};
use std::sync::Arc;

use crate::{
    models::{CreateUserRequest, MessageEvent, UpdateUserRequest, User},
    AppState,
};

pub async fn create_user(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<Value>), StatusCode> {
    let now = DateTime::now();
    let user = User {
        id: None,
        name: payload.name,
        email: payload.email,
        created_at: now,
        updated_at: now,
    };

    let collection = state.db.users_collection();
    let user_copy = user.clone();
    match collection.insert_one(user).await {
        Ok(result) => {
            let message = MessageEvent {
                user_id: result.inserted_id.as_object_id().unwrap().to_hex(),
                event_type: "user_created".to_string(),
                data: json!({"name": user_copy.name, "email": user_copy.email}),
                timestamp: now,
            };

            if let Err(_) = state.rabbitmq.publish_message("user_events", &message).await {
                eprintln!("Failed to publish user creation event");
            }

            Ok((
                StatusCode::CREATED,
                Json(json!({
                    "id": result.inserted_id,
                    "name": user_copy.name,
                    "email": user_copy.email,
                    "created_at": user_copy.created_at,
                    "updated_at": user_copy.updated_at
                })),
            ))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_users(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    let collection = state.db.users_collection();
    
    match collection.find(doc! {}).await {
        Ok(mut cursor) => {
            let mut users = Vec::new();
            while let Ok(Some(user)) = cursor.try_next().await {
                users.push(user);
            }
            Ok(Json(json!({"users": users})))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_user(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<User>, StatusCode> {
    let object_id = match ObjectId::parse_str(&id) {
        Ok(id) => id,
        Err(_) => return Err(StatusCode::BAD_REQUEST),
    };

    let collection = state.db.users_collection();
    
    match collection.find_one(doc! {"_id": object_id}).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn update_user(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<Value>, StatusCode> {
    let object_id = match ObjectId::parse_str(&id) {
        Ok(id) => id,
        Err(_) => return Err(StatusCode::BAD_REQUEST),
    };

    let mut update_doc = doc! {};
    let payload_copy = payload.clone();
    
    if let Some(name) = payload.name {
        update_doc.insert("name", name);
    }
    if let Some(email) = payload.email {
        update_doc.insert("email", email);
    }
    
    update_doc.insert("updated_at", DateTime::now());

    let collection = state.db.users_collection();
    
    match collection
        .update_one(doc! {"_id": object_id}, doc! {"$set": update_doc})
        .await
    {
        Ok(result) if result.matched_count > 0 => {
            let message = MessageEvent {
                user_id: id,
                event_type: "user_updated".to_string(),
                data: json!(payload_copy),
                timestamp: DateTime::now(),
            };

            if let Err(_) = state.rabbitmq.publish_message("user_events", &message).await {
                eprintln!("Failed to publish user update event");
            }

            Ok(Json(json!({"message": "User updated successfully"})))
        }
        Ok(_) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn delete_user(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    let object_id = match ObjectId::parse_str(&id) {
        Ok(id) => id,
        Err(_) => return Err(StatusCode::BAD_REQUEST),
    };

    let collection = state.db.users_collection();
    
    match collection.delete_one(doc! {"_id": object_id}).await {
        Ok(result) if result.deleted_count > 0 => {
            let message = MessageEvent {
                user_id: id,
                event_type: "user_deleted".to_string(),
                data: json!({}),
                timestamp: DateTime::now(),
            };

            if let Err(_) = state.rabbitmq.publish_message("user_events", &message).await {
                eprintln!("Failed to publish user deletion event");
            }

            Ok(Json(json!({"message": "User deleted successfully"})))
        }
        Ok(_) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

