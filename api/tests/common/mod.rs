use api::{database::MongoDB, rabbitmq::RabbitMQ, AppState};
use std::sync::Arc;

pub async fn setup_test_app_state() -> Result<Arc<AppState>, Box<dyn std::error::Error>> {
    // Gunakan test database dan test queue untuk integration testing
    let mongodb_uri = "mongodb://localhost:27017";
    let rabbitmq_uri = "amqp://guest:guest@localhost:5672";
    
    let db = MongoDB::new(mongodb_uri, "test_api_db").await?;
    let rabbitmq = RabbitMQ::new(rabbitmq_uri).await?;
    
    // Declare test queue
    rabbitmq.declare_queue("test_user_events").await?;
    
    let state = Arc::new(AppState { db, rabbitmq });
    Ok(state)
}

pub fn create_test_user_data() -> serde_json::Value {
    serde_json::json!({
        "name": "Integration Test User",
        "email": "integration@test.com"
    })
}

pub fn create_test_update_data() -> serde_json::Value {
    serde_json::json!({
        "name": "Updated Integration User",
        "email": "updated@test.com"
    })
}