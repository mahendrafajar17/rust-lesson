use api::database::MongoDB;
use mongodb::Client;

#[tokio::test]
async fn test_mongodb_new_invalid_uri() {
    let result = MongoDB::new("invalid_uri", "test_db").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_users_collection_name() {
    let client = Client::with_uri_str("mongodb://localhost:27017").await.unwrap();
    let db = client.database("test_db");
    let mongodb = MongoDB::new_with_client(db);
    
    let collection = mongodb.users_collection();
    assert_eq!(collection.name(), "users");
}

#[tokio::test]
async fn test_mongodb_struct_creation() {
    let client = Client::with_uri_str("mongodb://localhost:27017").await.unwrap();
    let db = client.database("test_database");
    let mongodb = MongoDB::new_with_client(db);
    
    assert_eq!(mongodb.database_name(), "test_database");
}