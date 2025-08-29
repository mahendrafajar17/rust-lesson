pub mod consumer;
pub mod database;
pub mod handlers;
pub mod models;
pub mod rabbitmq;

use database::MongoDB;
use rabbitmq::RabbitMQ;

pub struct AppState {
    pub db: MongoDB,
    pub rabbitmq: RabbitMQ,
}