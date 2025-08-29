use api::rabbitmq::RabbitMQ;
use api::models::MessageEvent;
use mongodb::bson::DateTime;
use serde_json::json;

#[tokio::test]
async fn test_rabbitmq_new_invalid_uri() {
    let result = RabbitMQ::new("invalid_uri").await;
    assert!(result.is_err());
}

#[test]
fn test_message_event_serialization_for_publish() {
    let event = MessageEvent {
        user_id: "test_user_id".to_string(),
        event_type: "test_event".to_string(),
        data: json!({"key": "value"}),
        timestamp: DateTime::now(),
    };

    let serialized = serde_json::to_string(&event);
    assert!(serialized.is_ok());
    
    let json_str = serialized.unwrap();
    assert!(json_str.contains("test_user_id"));
    assert!(json_str.contains("test_event"));
    assert!(json_str.contains("key"));
    assert!(json_str.contains("value"));
}

#[test]
fn test_message_event_payload_creation() {
    let event = MessageEvent {
        user_id: "507f1f77bcf86cd799439011".to_string(),
        event_type: "user_created".to_string(),
        data: json!({"name": "John Doe", "email": "john@example.com"}),
        timestamp: DateTime::now(),
    };

    let payload = serde_json::to_string(&event).unwrap();
    let bytes = payload.as_bytes();
    
    assert!(bytes.len() > 0);
    assert!(payload.len() > 0);
}

#[test]
fn test_message_event_different_types() {
    let events = vec![
        ("user_created", json!({"name": "John"})),
        ("user_updated", json!({"email": "new@example.com"})),
        ("user_deleted", json!({})),
    ];

    for (event_type, data) in events {
        let event = MessageEvent {
            user_id: "test_id".to_string(),
            event_type: event_type.to_string(),
            data,
            timestamp: DateTime::now(),
        };

        let serialized = serde_json::to_string(&event);
        assert!(serialized.is_ok());
        assert!(serialized.unwrap().contains(event_type));
    }
}