mod consumer;
mod database;
mod handlers;
mod models;
mod rabbitmq;

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;

use consumer::EventConsumer;
use database::MongoDB;
use rabbitmq::RabbitMQ;

pub struct AppState {
    db: MongoDB,
    rabbitmq: RabbitMQ,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mongodb_uri = "mongodb://coreeng:coreeng123@43.129.36.241:27017/test?connectTimeoutMS=300000&minPoolSize=0&maxPoolSize=1000&maxIdleTimeMS=5000&authSource=admin&authMechanism=SCRAM-SHA-1";
    let rabbitmq_uri = "amqp://guest:guest@localhost:5672";

    let db = MongoDB::new(mongodb_uri, "test").await?;
    let rabbitmq = RabbitMQ::new(rabbitmq_uri).await?;

    rabbitmq.declare_queue("user_events").await?;

    // Start consumer in background
    let consumer = EventConsumer::new(rabbitmq_uri).await?;
    let queue_name = "user_events";
    
    println!("🐰 Starting event consumer for queue: {}", queue_name);
    
    tokio::spawn(async move {
        if let Err(e) = consumer.start_consuming(queue_name).await {
            eprintln!("❌ Consumer error: {}", e);
        }
    });

    let state = Arc::new(AppState { db, rabbitmq });

    let app = Router::new()
        .route("/users", post(handlers::create_user))
        .route("/users", get(handlers::get_users))
        .route("/users/:id", get(handlers::get_user))
        .route("/users/:id", put(handlers::update_user))
        .route("/users/:id", delete(handlers::delete_user))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server running on http://localhost:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
