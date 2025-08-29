use lapin::{
    options::*, types::FieldTable, BasicProperties, Channel, Connection,
    ConnectionProperties, Result as LapinResult,
};
use anyhow::Result;
use crate::models::MessageEvent;

pub struct RabbitMQ {
    channel: Channel,
}

impl RabbitMQ {
    pub async fn new(uri: &str) -> Result<Self> {
        let conn = Connection::connect(uri, ConnectionProperties::default()).await?;
        let channel = conn.create_channel().await?;
        
        Ok(RabbitMQ { channel })
    }

    pub async fn declare_queue(&self, queue_name: &str) -> LapinResult<()> {
        self.channel
            .queue_declare(
                queue_name,
                QueueDeclareOptions::default(),
                FieldTable::default(),
            )
            .await?;
        Ok(())
    }

    pub async fn publish_message(&self, queue_name: &str, message: &MessageEvent) -> Result<()> {
        let payload = serde_json::to_string(message)?;
        
        self.channel
            .basic_publish(
                "",
                queue_name,
                BasicPublishOptions::default(),
                payload.as_bytes(),
                BasicProperties::default(),
            )
            .await?;
            
        Ok(())
    }

    // pub async fn consume_messages(&self, queue_name: &str) -> LapinResult<Consumer> {
    //     self.channel
    //         .basic_consume(
    //             queue_name,
    //             "api_consumer",
    //             BasicConsumeOptions::default(),
    //             FieldTable::default(),
    //         )
    //         .await
    // }
}

