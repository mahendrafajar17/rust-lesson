use api::models::*;
use mongodb::bson::{oid::ObjectId, DateTime};
use serde_json::json;

#[test]
fn test_user_serialization() {
    let user = User {
        id: Some(ObjectId::new()),
        name: "John Doe".to_string(),
        email: "john@example.com".to_string(),
        created_at: DateTime::now(),
        updated_at: DateTime::now(),
    };

    let serialized = serde_json::to_string(&user).unwrap();
    assert!(serialized.contains("John Doe"));
    assert!(serialized.contains("john@example.com"));
}

#[test]
fn test_user_deserialization() {
    let json_str = r#"{
        "name": "Jane Doe",
        "email": "jane@example.com",
        "created_at": {"$date": "2023-01-01T00:00:00Z"},
        "updated_at": {"$date": "2023-01-01T00:00:00Z"}
    }"#;

    let user: Result<User, _> = serde_json::from_str(json_str);
    assert!(user.is_ok());
    
    let user = user.unwrap();
    assert_eq!(user.name, "Jane Doe");
    assert_eq!(user.email, "jane@example.com");
    assert!(user.id.is_none());
}

#[test]
fn test_create_user_request() {
    let request = CreateUserRequest {
        name: "Test User".to_string(),
        email: "test@example.com".to_string(),
    };

    assert_eq!(request.name, "Test User");
    assert_eq!(request.email, "test@example.com");

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["name"], "Test User");
    assert_eq!(json["email"], "test@example.com");
}

#[test]
fn test_update_user_request_partial() {
    let request = UpdateUserRequest {
        name: Some("Updated Name".to_string()),
        email: None,
    };

    assert_eq!(request.name, Some("Updated Name".to_string()));
    assert_eq!(request.email, None);
}

#[test]
fn test_update_user_request_empty() {
    let request = UpdateUserRequest {
        name: None,
        email: None,
    };

    assert_eq!(request.name, None);
    assert_eq!(request.email, None);
}

#[test]
fn test_message_event_creation() {
    let event = MessageEvent {
        user_id: "507f1f77bcf86cd799439011".to_string(),
        event_type: "user_created".to_string(),
        data: json!({"name": "John", "email": "john@example.com"}),
        timestamp: DateTime::now(),
    };

    assert_eq!(event.user_id, "507f1f77bcf86cd799439011");
    assert_eq!(event.event_type, "user_created");
    assert_eq!(event.data["name"], "John");
    assert_eq!(event.data["email"], "john@example.com");
}

#[test]
fn test_message_event_serialization() {
    let event = MessageEvent {
        user_id: "507f1f77bcf86cd799439011".to_string(),
        event_type: "user_updated".to_string(),
        data: json!({"email": "newemail@example.com"}),
        timestamp: DateTime::now(),
    };

    let serialized = serde_json::to_string(&event).unwrap();
    assert!(serialized.contains("user_updated"));
    assert!(serialized.contains("507f1f77bcf86cd799439011"));
    assert!(serialized.contains("newemail@example.com"));
}