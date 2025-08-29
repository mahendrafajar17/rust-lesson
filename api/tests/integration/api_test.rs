use serde_json::json;

#[tokio::test]
async fn test_api_models_compilation() {
    // Test bahwa models dapat digunakan tanpa error
    use api::models::*;
    use mongodb::bson::{oid::ObjectId, DateTime};
    
    let _user = User {
        id: Some(ObjectId::new()),
        name: "Test User".to_string(),
        email: "test@example.com".to_string(),
        created_at: DateTime::now(),
        updated_at: DateTime::now(),
    };
    
    assert!(true); // Jika sampai sini berarti models berhasil dibuat
}

#[test]
fn test_request_body_serialization() {
    let user_data = json!({
        "name": "Test User",
        "email": "test@example.com"
    });
    
    let serialized = serde_json::to_string(&user_data).unwrap();
    assert!(serialized.contains("Test User"));
    assert!(serialized.contains("test@example.com"));
}

#[test]
fn test_update_request_serialization() {
    let update_data = json!({
        "name": "Updated User",
        "email": "updated@example.com"
    });
    
    let serialized = serde_json::to_string(&update_data).unwrap();
    assert!(serialized.contains("Updated User"));
    assert!(serialized.contains("updated@example.com"));
}