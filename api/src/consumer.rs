use lapin::{
    options::*,
    types::FieldTable,
    Connection, ConnectionProperties,
};
use futures_util::stream::StreamExt;
use serde_json;
use anyhow::Result;

use crate::models::MessageEvent;

pub struct EventConsumer {
    connection: Connection,
}

impl EventConsumer {
    pub async fn new(uri: &str) -> Result<Self> {
        let connection = Connection::connect(uri, ConnectionProperties::default()).await?;
        
        Ok(EventConsumer { connection })
    }

    pub async fn start_consuming(&self, queue_name: &str) -> Result<()> {
        let channel = self.connection.create_channel().await?;

        // Declare queue if not exists
        channel
            .queue_declare(
                queue_name,
                QueueDeclareOptions::default(),
                FieldTable::default(),
            )
            .await?;

        let consumer = channel
            .basic_consume(
                queue_name,
                "event_consumer",
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await?;

        println!("🚀 Consumer started, waiting for messages on queue: {}", queue_name);
        
        // Consume messages
        consumer.for_each(|delivery| async move {
            if let Ok(delivery) = delivery {
                let data = String::from_utf8_lossy(&delivery.data);
                
                match self.process_message(&data).await {
                    Ok(_) => {
                        println!("✅ Message processed successfully");
                        // Acknowledge message
                        if let Err(e) = delivery.ack(BasicAckOptions::default()).await {
                            eprintln!("❌ Failed to acknowledge message: {}", e);
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ Failed to process message: {}", e);
                        // Reject and requeue message
                        if let Err(e) = delivery.nack(BasicNackOptions { 
                            multiple: false, 
                            requeue: true 
                        }).await {
                            eprintln!("❌ Failed to nack message: {}", e);
                        }
                    }
                }
            }
        }).await;

        Ok(())
    }

    async fn process_message(&self, message_data: &str) -> Result<()> {
        println!("📨 Received message: {}", message_data);
        
        // Parse JSON message
        let event: MessageEvent = serde_json::from_str(message_data)?;
        
        // Process based on event type
        match event.event_type.as_str() {
            "user_created" => {
                self.handle_user_created(&event).await?;
            }
            "user_updated" => {
                self.handle_user_updated(&event).await?;
            }
            "user_deleted" => {
                self.handle_user_deleted(&event).await?;
            }
            _ => {
                println!("⚠️ Unknown event type: {}", event.event_type);
            }
        }
        
        Ok(())
    }

    async fn handle_user_created(&self, event: &MessageEvent) -> Result<()> {
        println!("🎉 User created event:");
        println!("   - User ID: {}", event.user_id);
        println!("   - Data: {}", event.data);
        println!("   - Timestamp: {}", event.timestamp);
        
        // Here you can add business logic like:
        // - Send welcome email
        // - Update analytics
        // - Sync with external systems
        // - Log to audit trail
        
        // Simulate some processing time
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        Ok(())
    }

    async fn handle_user_updated(&self, event: &MessageEvent) -> Result<()> {
        println!("📝 User updated event:");
        println!("   - User ID: {}", event.user_id);
        println!("   - Data: {}", event.data);
        println!("   - Timestamp: {}", event.timestamp);
        
        // Business logic for user updates:
        // - Invalidate cache
        // - Update search index
        // - Notify related services
        
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        
        Ok(())
    }

    async fn handle_user_deleted(&self, event: &MessageEvent) -> Result<()> {
        println!("🗑️ User deleted event:");
        println!("   - User ID: {}", event.user_id);
        println!("   - Timestamp: {}", event.timestamp);
        
        // Business logic for user deletion:
        // - Clean up user data
        // - Remove from search index
        // - Archive related records
        // - Send confirmation email
        
        tokio::time::sleep(tokio::time::Duration::from_millis(75)).await;
        
        Ok(())
    }
}