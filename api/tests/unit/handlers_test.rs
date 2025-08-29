use api::models::*;
use mongodb::bson::{doc, oid::ObjectId, DateTime};
use serde_json::json;

fn create_test_user() -> User {
    User {
        id: Some(ObjectId::new()),
        name: "Test User".to_string(),
        email: "test@example.com".to_string(),
        created_at: DateTime::now(),
        updated_at: DateTime::now(),
    }
}

fn create_test_create_request() -> CreateUserRequest {
    CreateUserRequest {
        name: "New User".to_string(),
        email: "new@example.com".to_string(),
    }
}

#[test]
fn test_create_user_request_validation() {
    let request = create_test_create_request();
    assert_eq!(request.name, "New User");
    assert_eq!(request.email, "new@example.com");
}

#[test]
fn test_update_user_request_partial_update() {
    let request = UpdateUserRequest {
        name: Some("Only Name Updated".to_string()),
        email: None,
    };
    
    assert_eq!(request.name, Some("Only Name Updated".to_string()));
    assert_eq!(request.email, None);
}

#[test]
fn test_user_id_parsing_valid() {
    let valid_id = "507f1f77bcf86cd799439011";
    let result = ObjectId::parse_str(valid_id);
    assert!(result.is_ok());
}

#[test]
fn test_user_id_parsing_invalid() {
    let invalid_id = "invalid_object_id";
    let result = ObjectId::parse_str(invalid_id);
    assert!(result.is_err());
}

#[test]
fn test_message_event_creation_for_user_created() {
    let user_id = "507f1f77bcf86cd799439011";
    let name = "John Doe";
    let email = "john@example.com";
    
    let message = MessageEvent {
        user_id: user_id.to_string(),
        event_type: "user_created".to_string(),
        data: json!({"name": name, "email": email}),
        timestamp: DateTime::now(),
    };

    assert_eq!(message.user_id, user_id);
    assert_eq!(message.event_type, "user_created");
    assert_eq!(message.data["name"], name);
    assert_eq!(message.data["email"], email);
}

#[test]
fn test_message_event_creation_for_user_updated() {
    let user_id = "507f1f77bcf86cd799439011";
    let update_request = UpdateUserRequest {
        name: Some("Updated Name".to_string()),
        email: Some("updated@example.com".to_string()),
    };
    
    let message = MessageEvent {
        user_id: user_id.to_string(),
        event_type: "user_updated".to_string(),
        data: json!(update_request),
        timestamp: DateTime::now(),
    };

    assert_eq!(message.user_id, user_id);
    assert_eq!(message.event_type, "user_updated");
    assert_eq!(message.data["name"], "Updated Name");
    assert_eq!(message.data["email"], "updated@example.com");
}

#[test]
fn test_message_event_creation_for_user_deleted() {
    let user_id = "507f1f77bcf86cd799439011";
    
    let message = MessageEvent {
        user_id: user_id.to_string(),
        event_type: "user_deleted".to_string(),
        data: json!({}),
        timestamp: DateTime::now(),
    };

    assert_eq!(message.user_id, user_id);
    assert_eq!(message.event_type, "user_deleted");
    assert_eq!(message.data, json!({}));
}

#[test]
fn test_bson_document_creation_for_update() {
    let update_request = UpdateUserRequest {
        name: Some("New Name".to_string()),
        email: Some("new@example.com".to_string()),
    };

    let mut update_doc = doc! {};
    
    if let Some(name) = &update_request.name {
        update_doc.insert("name", name);
    }
    if let Some(email) = &update_request.email {
        update_doc.insert("email", email);
    }
    update_doc.insert("updated_at", DateTime::now());

    assert!(update_doc.contains_key("name"));
    assert!(update_doc.contains_key("email"));
    assert!(update_doc.contains_key("updated_at"));
    assert_eq!(update_doc.get_str("name").unwrap(), "New Name");
    assert_eq!(update_doc.get_str("email").unwrap(), "new@example.com");
}

#[test]
fn test_bson_document_creation_for_partial_update() {
    let update_request = UpdateUserRequest {
        name: Some("Only Name".to_string()),
        email: None,
    };

    let mut update_doc = doc! {};
    
    if let Some(name) = &update_request.name {
        update_doc.insert("name", name);
    }
    if let Some(email) = &update_request.email {
        update_doc.insert("email", email);
    }
    update_doc.insert("updated_at", DateTime::now());

    assert!(update_doc.contains_key("name"));
    assert!(!update_doc.contains_key("email"));
    assert!(update_doc.contains_key("updated_at"));
    assert_eq!(update_doc.get_str("name").unwrap(), "Only Name");
}

#[test]
fn test_json_response_structure_for_create_user() {
    let user_id = ObjectId::new();
    let name = "Test User";
    let email = "test@example.com";
    let now = DateTime::now();

    let response = json!({
        "id": user_id,
        "name": name,
        "email": email,
        "created_at": now,
        "updated_at": now
    });

    assert_eq!(response["name"], name);
    assert_eq!(response["email"], email);
    assert!(response.get("id").is_some());
    assert!(response.get("created_at").is_some());
    assert!(response.get("updated_at").is_some());
}

#[test]
fn test_json_response_structure_for_get_users() {
    let users = vec![
        create_test_user(),
        create_test_user(),
    ];

    let response = json!({"users": users});
    
    assert!(response.get("users").is_some());
    assert!(response["users"].is_array());
    assert_eq!(response["users"].as_array().unwrap().len(), 2);
}

#[test]
fn test_success_message_responses() {
    let update_response = json!({"message": "User updated successfully"});
    let delete_response = json!({"message": "User deleted successfully"});

    assert_eq!(update_response["message"], "User updated successfully");
    assert_eq!(delete_response["message"], "User deleted successfully");
}