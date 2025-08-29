use mongodb::{Client, Collection, Database};
use anyhow::Result;
use crate::models::User;

pub struct MongoDB {
    db: Database,
}

impl MongoDB {
    pub async fn new(uri: &str, db_name: &str) -> Result<Self> {
        let client = Client::with_uri_str(uri).await?;
        let db = client.database(db_name);
        
        Ok(MongoDB { db })
    }

    pub fn new_with_client(db: Database) -> Self {
        MongoDB { db }
    }

    pub fn users_collection(&self) -> Collection<User> {
        self.db.collection("users")
    }

    pub fn database_name(&self) -> &str {
        self.db.name()
    }
}

