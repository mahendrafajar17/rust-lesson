# Panduan Lengkap Event-Driven API Rust untuk Pemula

Ini adalah panduan lengkap untuk memahami API event-driven yang dibuat dengan Rust, MongoDB, dan RabbitMQ. Panduan ini ditujukan untuk programmer pemula yang ingin belajar Rust dan event-driven architecture.

## 📚 Apa itu Rust?

Rust adalah bahasa pemrograman sistem yang fokus pada keamanan memori, kecepatan, dan concurrency. Rust menggunakan sistem ownership yang unik untuk mencegah bug memory safety tanpa garbage collector.

## 🏗️ Struktur Project

```
api/
├── Cargo.toml          # File konfigurasi dependency (seperti package.json di Node.js)
├── src/
│   ├── main.rs         # Entry point aplikasi + consumer integration
│   ├── models.rs       # Definisi struktur data
│   ├── database.rs     # Koneksi ke MongoDB
│   ├── rabbitmq.rs     # Event publisher ke RabbitMQ
│   ├── consumer.rs     # Event consumer service
│   └── handlers.rs     # Logic untuk handle HTTP requests
├── README.md
└── BEGINNER_GUIDE.md
```

## 📦 Dependencies (Cargo.toml)

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }     # Runtime async
axum = "0.7"                                       # Web framework
mongodb = "3.1"                                    # MongoDB driver
lapin = "2.5"                                      # RabbitMQ client
serde = { version = "1.0", features = ["derive"] } # Serialization
serde_json = "1.0"                                 # JSON handling
uuid = { version = "1.0", features = ["v4"] }     # UUID generator
anyhow = "1.0"                                     # Error handling
tower = "0.5"                                      # Middleware
tower-http = { version = "0.6", features = ["cors"] } # CORS support
futures-util = "0.3"                              # Async utilities
```

## 🔧 Penjelasan Setiap File

### 1. models.rs - Definisi Data

```rust
// Derive macro untuk auto-generate implementation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,  // Optional karena auto-generate di MongoDB
    pub name: String,
    pub email: String,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}
```

**Konsep penting:**
- `#[derive(...)]` = Macro untuk auto-generate code
- `Option<T>` = Rust's way untuk handle nullable values (tidak ada null di Rust!)
- `pub` = Public visibility
- `String` vs `&str` = Owned string vs string slice

### 2. database.rs - Koneksi MongoDB

```rust
pub struct MongoDB {
    db: Database,  // MongoDB database instance
}

impl MongoDB {
    // Constructor pattern dalam Rust
    pub async fn new(uri: &str, db_name: &str) -> Result<Self> {
        let client = Client::with_uri_str(uri).await?;  // ? = error propagation
        let db = client.database(db_name);
        
        Ok(MongoDB { db })  // Return Self wrapped dalam Result
    }

    // Method untuk mendapatkan collection
    pub fn users_collection(&self) -> Collection<User> {
        self.db.collection("users")
    }
}
```

**Konsep penting:**
- `impl` block = Tempat mendefinisikan methods
- `async fn` = Asynchronous function
- `Result<T>` = Rust's error handling type
- `&self` = Immutable reference to self
- `?` operator = Early return jika error

### 3. rabbitmq.rs - Message Queue

```rust
impl RabbitMQ {
    pub async fn new(uri: &str) -> Result<Self> {
        let conn = Connection::connect(uri, ConnectionProperties::default()).await?;
        let channel = conn.create_channel().await?;
        
        Ok(RabbitMQ { channel })
    }

    pub async fn publish_message(&self, queue_name: &str, message: &MessageEvent) -> Result<()> {
        let payload = serde_json::to_string(message)?;  // Serialize to JSON
        
        self.channel
            .basic_publish(
                "",
                queue_name,
                BasicPublishOptions::default(),
                payload.as_bytes(),    // Convert string to bytes
                BasicProperties::default(),
            )
            .await?;
            
        Ok(())  // Return unit type wrapped in Result
    }
}
```

**Konsep penting:**
- `&str` = String slice (borrowed)
- `as_bytes()` = Convert string to byte array
- `()` = Unit type (seperti void di bahasa lain)

### 4. handlers.rs - HTTP Handlers

```rust
pub async fn create_user(
    State(state): State<Arc<AppState>>,    // Axum extractor untuk state
    Json(payload): Json<CreateUserRequest>, // Axum extractor untuk JSON body
) -> Result<(StatusCode, Json<Value>), StatusCode> {
    
    let now = DateTime::now();
    let user = User {
        id: None,  // MongoDB akan auto-generate
        name: payload.name,
        email: payload.email,
        created_at: now,
        updated_at: now,
    };

    let collection = state.db.users_collection();
    let user_copy = user.clone();  // Clone karena ownership
    
    match collection.insert_one(user).await {  // Pattern matching
        Ok(result) => {
            // Publish event ke RabbitMQ
            let message = MessageEvent { /* ... */ };
            state.rabbitmq.publish_message("user_events", &message).await;
            
            Ok((StatusCode::CREATED, Json(json!({ /* response */ }))))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
```

**Konsep penting:**
- `Arc<T>` = Atomic Reference Counting (untuk sharing data antar threads)
- `match` = Pattern matching (seperti switch tapi lebih powerful)
- `clone()` = Membuat copy dari data (karena ownership rules)
- `json!()` = Macro untuk membuat JSON

### 5. consumer.rs - Event Consumer Service

```rust
pub struct EventConsumer {
    connection: Connection,
}

impl EventConsumer {
    pub async fn start_consuming(&self, queue_name: &str) -> Result<()> {
        let channel = self.connection.create_channel().await?;
        
        // Declare queue
        channel.queue_declare(queue_name, QueueDeclareOptions::default(), FieldTable::default()).await?;
        
        // Start consuming
        let consumer = channel.basic_consume(
            queue_name,
            "event_consumer", 
            BasicConsumeOptions::default(),
            FieldTable::default()
        ).await?;
        
        // Process messages
        consumer.for_each(|delivery| async move {
            if let Ok(delivery) = delivery {
                match self.process_message(&delivery.data).await {
                    Ok(_) => delivery.ack(BasicAckOptions::default()).await,  // Success
                    Err(_) => delivery.nack(BasicNackOptions { requeue: true }).await, // Retry
                }
            }
        }).await;
    }
    
    async fn process_message(&self, data: &[u8]) -> Result<()> {
        let event: MessageEvent = serde_json::from_slice(data)?;
        
        match event.event_type.as_str() {
            "user_created" => self.handle_user_created(&event).await?,
            "user_updated" => self.handle_user_updated(&event).await?,
            "user_deleted" => self.handle_user_deleted(&event).await?,
            _ => println!("Unknown event: {}", event.event_type),
        }
        Ok(())
    }
}
```

**Konsep penting:**
- `for_each()` = Stream processing untuk async iteration
- `ack()` = Acknowledge message (sukses diproses)
- `nack()` = Negative acknowledge (gagal, requeue untuk retry)
- `tokio::spawn()` = Spawn task di background

### 6. main.rs - Entry Point + Consumer Integration

```rust
pub struct AppState {
    db: MongoDB,
    rabbitmq: RabbitMQ,
}

#[tokio::main]  // Macro untuk async main function
async fn main() -> anyhow::Result<()> {
    // Connection strings
    let mongodb_uri = "mongodb://coreeng:coreeng123@43.129.36.241:27017/test?connectTimeoutMS=300000&minPoolSize=0&maxPoolSize=1000&maxIdleTimeMS=5000&authSource=admin&authMechanism=SCRAM-SHA-1";
    let rabbitmq_uri = "amqp://guest:guest@localhost:5672";  // Penting: tanpa trailing slash
    
    // Setup connections
    let db = MongoDB::new(mongodb_uri, "test").await?;
    let rabbitmq = RabbitMQ::new(rabbitmq_uri).await?;
    
    // Setup queue
    rabbitmq.declare_queue("user_events").await?;
    
    // Start consumer in background
    let consumer = EventConsumer::new(rabbitmq_uri).await?;
    tokio::spawn(async move {
        consumer.start_consuming("user_events").await
    });

    // Create shared state
    let state = Arc::new(AppState { db, rabbitmq });

    // Setup routes
    let app = Router::new()
        .route("/users", post(handlers::create_user))
        .route("/users", get(handlers::get_users))
        .route("/users/:id", get(handlers::get_user))
        .route("/users/:id", put(handlers::update_user))
        .route("/users/:id", delete(handlers::delete_user))
        .layer(CorsLayer::permissive())
        .with_state(state);

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server running on http://localhost:3000");
    
    axum::serve(listener, app).await?;
    Ok(())
}
```

## 🔑 Konsep Penting Rust

### 1. Ownership System
```rust
let s1 = String::from("hello");
let s2 = s1;  // s1 moved to s2, s1 tidak bisa dipakai lagi
// println!("{}", s1);  // ERROR! s1 sudah moved

let s3 = s2.clone();  // Explicit clone
// Sekarang s2 dan s3 bisa dipakai
```

### 2. Borrowing & References
```rust
fn calculate_length(s: &String) -> usize {  // & = borrow
    s.len()  // s adalah reference, tidak memiliki data
}  // s keluar dari scope, tapi tidak drop data karena tidak memiliki

let s1 = String::from("hello");
let len = calculate_length(&s1);  // Pass reference
println!("Length of '{}' is {}.", s1, len);  // s1 masih bisa dipakai
```

### 3. Error Handling dengan Result
```rust
// Result<T, E> = Ok(T) | Err(E)
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// Usage
match divide(10.0, 2.0) {
    Ok(result) => println!("Result: {}", result),
    Err(error) => println!("Error: {}", error),
}

// Atau dengan ? operator
fn calculate() -> Result<f64, String> {
    let result = divide(10.0, 2.0)?;  // Early return jika error
    Ok(result * 2.0)
}
```

### 4. Pattern Matching
```rust
let number = Some(7);

match number {
    Some(n) if n > 5 => println!("Big number: {}", n),
    Some(n) => println!("Small number: {}", n),
    None => println!("No number"),
}

// Atau dengan if let
if let Some(n) = number {
    println!("Got number: {}", n);
}
```

## 🚀 Cara Menjalankan

### Prerequisites
1. **Install Rust:**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Install MongoDB dan RabbitMQ:**
   ```bash
   # macOS dengan Homebrew
   brew install mongodb-community rabbitmq
   
   # Start services
   brew services start mongodb-community
   brew services start rabbitmq
   
   # Ubuntu/Debian
   sudo apt install mongodb rabbitmq-server
   sudo systemctl start mongodb
   sudo systemctl start rabbitmq-server
   ```

### Menjalankan Project
1. **Clone/Download project ini**

2. **Install dependencies:**
   ```bash
   cargo build
   ```

3. **Pastikan MongoDB dan RabbitMQ running:**
   ```bash
   # Check MongoDB (should connect successfully)
   mongosh mongodb://coreeng:coreeng123@43.129.36.241:27017/test
   
   # Check RabbitMQ (should show running)
   brew services list | grep rabbitmq
   # atau
   sudo systemctl status rabbitmq-server
   ```

4. **Jalankan server:**
   ```bash
   cargo run
   ```
   
   Jika berhasil, akan muncul:
   ```
   Server running on http://localhost:3000
   ```

5. **Test API:**
   ```bash
   # Buat user baru
   curl -X POST http://localhost:3000/users \
     -H "Content-Type: application/json" \
     -d '{"name": "John Doe", "email": "john@example.com"}'
   
   # List users
   curl http://localhost:3000/users
   ```

## 🔍 Testing API

### Buat User Baru
```bash
curl -X POST http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Alice Johnson", 
    "email": "alice@example.com"
  }'
```

Response:
```json
{
  "id": {"$oid": "689c437af0df6e152e926aa5"},
  "name": "Alice Johnson",
  "email": "alice@example.com",
  "created_at": {"$date": {"$numberLong": "1755071353981"}},
  "updated_at": {"$date": {"$numberLong": "1755071353981"}}
}
```

### Get User by ID
```bash
curl http://localhost:3000/users/689c437af0df6e152e926aa5
```

### Update User
```bash
curl -X PUT http://localhost:3000/users/689c437af0df6e152e926aa5 \
  -H "Content-Type: application/json" \
  -d '{"name": "Alice Smith", "email": "alice.smith@example.com"}'
```

### Delete User
```bash
curl -X DELETE http://localhost:3000/users/689c437af0df6e152e926aa5
```

## 🎯 Tips Belajar Rust

1. **Pahami Ownership:** Ini yang membedakan Rust dari bahasa lain
2. **Gunakan Compiler:** Rust compiler sangat membantu dengan error messages
3. **Mulai dari Result & Option:** Rust tidak punya null/exceptions
4. **Pattern Matching:** Sangat powerful, pelajari `match` dan `if let`
5. **Async/Await:** Mirip dengan JavaScript tapi dengan ownership rules

## 🛠️ Command Berguna

```bash
# Build project
cargo build

# Run project
cargo run

# Check syntax tanpa compile
cargo check

# Run tests
cargo test

# Format code
cargo fmt

# Linting
cargo clippy

# Update dependencies
cargo update
```

## 📚 Resource Belajar

- [The Rust Book](https://doc.rust-lang.org/book/) - Official book
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Learn by examples
- [Rustlings](https://github.com/rust-lang/rustlings) - Interactive exercises
- [Axum Documentation](https://docs.rs/axum/) - Web framework docs

## 🐛 Troubleshooting Common Issues

### 1. RabbitMQ Connection Error
```
Error: protocol error: AMQP hard error: NOT-ALLOWED: NOT_ALLOWED - vhost not found
```
**Solusi:** Pastikan RabbitMQ URI benar:
```rust
// Benar
let rabbitmq_uri = "amqp://guest:guest@localhost:5672";
// Atau
let rabbitmq_uri = "amqp://guest:guest@localhost:5672/%2F";

// Salah
let rabbitmq_uri = "amqp://guest:guest@localhost:5672/";
```

### 2. MongoDB Connection Timeout
```
Error: Kind: ServerSelection, labels: {}
```
**Solusi:** Pastikan MongoDB running dan connection string benar:
```bash
# Check MongoDB status
mongosh mongodb://coreeng:coreeng123@43.129.36.241:27017/test
```

### 3. Compilation Errors
```
error[E0382]: borrow of moved value
```
**Solusi:** Gunakan `.clone()` sebelum move:
```rust
let user_copy = user.clone();
match collection.insert_one(user).await {
    // use user_copy for other operations
}
```

### 4. Port Already in Use
```
Error: Address already in use (os error 48)
```
**Solusi:** Kill process yang menggunakan port 3000:
```bash
lsof -ti:3000 | xargs kill -9
```

## 🤔 FAQ

**Q: Kenapa pakai `Arc<AppState>`?**
A: Arc = Atomic Reference Counting, untuk sharing data antar threads dengan aman.

**Q: Apa bedanya `String` dan `&str`?**
A: `String` = owned, heap-allocated. `&str` = borrowed, string slice.

**Q: Kenapa perlu `clone()`?**
A: Karena Rust ownership rules, data hanya bisa dimiliki satu owner pada satu waktu.

**Q: Apa itu `?` operator?**
A: Shorthand untuk early return jika Result adalah Err atau Option adalah None.

**Q: Mengapa RabbitMQ diperlukan untuk API sederhana ini?**
A: RabbitMQ digunakan untuk event-driven architecture. Setiap operasi CRUD mengirim event yang bisa diproses oleh service lain secara asynchronous.

**Q: Bagaimana cara melihat message di RabbitMQ?**
A: Buka RabbitMQ Management UI di http://localhost:15672 (username: guest, password: guest).

## 🎉 Selamat!

Anda telah mempelajari dasar-dasar Rust melalui project API sederhana ini. Terus berlatih dan jangan takut dengan compiler errors - mereka adalah teman Anda!