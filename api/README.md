# Simple Event-Driven REST API with MongoDB and RabbitMQ

API sederhana menggunakan Rust, MongoDB, dan RabbitMQ untuk pembelajaran event-driven architecture.

## Fitur

- ✅ CRUD operations untuk User
- 🗄️ Integrasi dengan MongoDB
- 📨 Event publishing ke RabbitMQ
- 🐰 Real-time event consumer
- 🔄 Event-driven architecture
- 🌐 RESTful API endpoints
- ⚡ Async processing dengan Tokio

## Endpoints

### Users
- `POST /users` - Membuat user baru
- `GET /users` - Mendapatkan semua users
- `GET /users/:id` - Mendapatkan user berdasarkan ID
- `PUT /users/:id` - Update user
- `DELETE /users/:id` - Hapus user

## Prerequisites

1. **Install MongoDB dan RabbitMQ:**
   ```bash
   # macOS
   brew install mongodb-community rabbitmq
   brew services start mongodb-community
   brew services start rabbitmq
   
   # Ubuntu/Debian
   sudo apt install mongodb rabbitmq-server
   sudo systemctl start mongodb
   sudo systemctl start rabbitmq-server
   ```

2. **Install Rust:**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

## Menjalankan API

```bash
cargo run
```

Output yang diharapkan:
```
🐰 Starting event consumer for queue: user_events
Server running on http://localhost:3000
🚀 Consumer started, waiting for messages on queue: user_events
```

Server akan berjalan di http://localhost:3000 dengan consumer yang berjalan bersamaan.

## Contoh Request

### Membuat User Baru
```bash
curl -X POST http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -d '{"name": "John Doe", "email": "john@example.com"}'
```

**Response:**
```json
{
  "id": {"$oid": "689c44e6711bf477db146c36"},
  "name": "John Doe",
  "email": "john@example.com",
  "created_at": {"$date": {"$numberLong": "1755071718002"}},
  "updated_at": {"$date": {"$numberLong": "1755071718002"}}
}
```

**Consumer Output:**
```
📨 Received message: {"user_id":"689c44e6711bf477db146c36","event_type":"user_created"...}
🎉 User created event:
   - User ID: 689c44e6711bf477db146c36
   - Data: {"name":"John Doe","email":"john@example.com"}
✅ Message processed successfully
```

### Mendapatkan Semua Users
```bash
curl http://localhost:3000/users
```

### Mendapatkan User Berdasarkan ID
```bash
curl http://localhost:3000/users/689c44e6711bf477db146c36
```

### Update User
```bash
curl -X PUT http://localhost:3000/users/689c44e6711bf477db146c36 \
  -H "Content-Type: application/json" \
  -d '{"name": "Jane Doe", "email": "jane@example.com"}'
```

**Consumer Output:**
```
📝 User updated event:
   - User ID: 689c44e6711bf477db146c36
   - Data: {"name":"Jane Doe","email":"jane@example.com"}
✅ Message processed successfully
```

### Hapus User
```bash
curl -X DELETE http://localhost:3000/users/689c44e6711bf477db146c36
```

**Consumer Output:**
```
🗑️ User deleted event:
   - User ID: 689c44e6711bf477db146c36
✅ Message processed successfully
```

## Event-Driven Architecture

### Publisher (API Handlers)
Setiap operasi CRUD akan mengirim event ke RabbitMQ queue `user_events`:
- 🎉 `user_created` - Ketika user baru dibuat
- 📝 `user_updated` - Ketika user diupdate  
- 🗑️ `user_deleted` - Ketika user dihapus

### Consumer (Event Processor)
Consumer berjalan bersamaan dengan API server dan memproses events secara real-time:
- ✅ **Acknowledge** messages yang berhasil diproses
- ❌ **Nack & Requeue** messages yang gagal diproses
- 🔄 **Error handling** dengan retry mechanism
- 📊 **Event logging** untuk monitoring

### Event Message Format
```json
{
  "user_id": "689c44e6711bf477db146c36",
  "event_type": "user_created",
  "data": {
    "name": "John Doe",
    "email": "john@example.com"
  },
  "timestamp": {
    "$date": {"$numberLong": "1755071718002"}
  }
}
```

### Use Cases
Event consumer dapat digunakan untuk:
- 📧 Mengirim welcome email saat user dibuat
- 📊 Update analytics dan metrics
- 🔄 Sync dengan external systems
- 📝 Audit logging
- 💾 Data backup dan archiving
- 🔍 Update search indexes

## Struktur Project

```
api/
├── src/                          # 🚀 Source code
│   ├── lib.rs                   # Library entry point
│   ├── main.rs                  # Binary entry point, server setup
│   ├── models.rs                # Data structures (User, MessageEvent, Requests)
│   ├── database.rs              # MongoDB connection handler
│   ├── rabbitmq.rs              # RabbitMQ publisher
│   ├── consumer.rs              # Event consumer service
│   └── handlers.rs              # HTTP request handlers
├── tests/                        # 🧪 Test suite
│   ├── unit/                    # Unit tests (26 tests)
│   ├── integration/             # Integration tests (3 tests)
│   ├── common/                  # Shared test utilities
│   └── lib.rs                   # Test entry point
├── scripts/                      # 📜 Helper scripts
│   ├── test.sh                  # Test runner (10 commands)
│   └── sonar.sh                 # SonarQube analysis runner
├── .github/workflows/            # 🔄 CI/CD pipelines
│   └── ci.yml                   # GitHub Actions workflow
├── target/                       # 📦 Build artifacts
│   ├── coverage/                # Test coverage reports
│   └── clippy/                  # Clippy analysis
├── sonar-project.properties      # 🔍 SonarQube configuration
├── Cargo.toml                    # 📋 Dependencies & project config
└── README.md                     # 📚 Documentation
```

## Dependencies

- **Axum** - Modern web framework
- **MongoDB** - NoSQL database
- **Lapin** - RabbitMQ client
- **Tokio** - Async runtime
- **Serde** - JSON serialization
- **Futures-util** - Stream processing utilities
- **Anyhow** - Error handling

## Testing

### Struktur Testing
Project menggunakan Rust testing best practices dengan pemisahan yang jelas:

```
tests/
├── unit/                    # Unit tests terpisah dari source code
│   ├── mod.rs              # Module declarations
│   ├── models_test.rs      # Tests untuk models.rs
│   ├── database_test.rs    # Tests untuk database.rs  
│   ├── rabbitmq_test.rs    # Tests untuk rabbitmq.rs
│   └── handlers_test.rs    # Tests untuk handlers.rs
├── integration/             # Integration tests
│   ├── mod.rs
│   └── api_test.rs         # End-to-end API tests
├── common/                  # Shared test utilities
│   └── mod.rs              # Common test functions
└── lib.rs                  # Test entry point
```

### Menjalankan Tests

#### Menggunakan Test Script (Recommended)
```bash
# Buat script executable (hanya sekali)
chmod +x scripts/test.sh

# Semua tests
./scripts/test.sh

# Unit tests saja (26 tests)
./scripts/test.sh unit

# Integration tests saja (3 tests)  
./scripts/test.sh integration

# Test specific modules
./scripts/test.sh models
./scripts/test.sh database
./scripts/test.sh rabbitmq
./scripts/test.sh handlers

# Test dengan output detail
./scripts/test.sh verbose

# Watch mode (install cargo-watch jika belum ada)
./scripts/test.sh watch

# Test coverage (install cargo-tarpaulin jika belum ada)
./scripts/test.sh coverage

# Benchmark tests
./scripts/test.sh bench
```

#### Manual Cargo Commands
```bash
# Semua tests
cargo test

# Unit tests
cargo test --test lib unit::

# Integration tests
cargo test --test lib integration::

# Test dengan output detail
cargo test -- --nocapture

# Test berdasarkan pattern
cargo test user
cargo test tests::unit::models_test
```

### Jenis Tests

#### 1. Unit Tests
- **Location**: `tests/unit/`
- **Purpose**: Test individual functions dan logic
- **Coverage**: Models, database operations, message serialization
- **No External Dependencies**: Tidak memerlukan MongoDB/RabbitMQ

```bash
# Example output
running 26 tests
test unit::models_test::test_user_serialization ... ok
test unit::models_test::test_message_event_creation ... ok
test unit::database_test::test_mongodb_new_invalid_uri ... ok
```

#### 2. Integration Tests  
- **Location**: `tests/integration/`
- **Purpose**: Test interactions between components
- **Coverage**: API routes, request/response flow
- **May Require External Services**: MongoDB/RabbitMQ untuk full integration

#### 3. Test Utilities
- **Location**: `tests/common/`
- **Purpose**: Shared test helpers dan mock data
- **Functions**: Test data creation, mock app state setup

### Test Dependencies
Ditambahkan di `Cargo.toml`:
```toml
[dev-dependencies]
tokio-test = "0.4"     # Async testing utilities
mockall = "0.12"       # Mocking framework
assert_matches = "1.5"  # Pattern matching assertions
```

### Optional Development Tools
```bash
# Install cargo-watch untuk auto-testing
cargo install cargo-watch

# Install cargo-tarpaulin untuk test coverage (Linux/WSL)
cargo install cargo-tarpaulin

# Install cargo-nextest untuk faster testing
cargo install cargo-nextest
```

### Testing Best Practices

#### ✅ Do:
- Pisahkan unit tests dari source code
- Gunakan descriptive test names
- Test edge cases dan error conditions  
- Mock external dependencies untuk unit tests
- Gunakan `#[tokio::test]` untuk async tests

#### ❌ Don't:
- Jangan test implementation details
- Jangan hardcode test data yang bisa berubah
- Jangan skip error case testing
- Jangan test external services di unit tests

### CI/CD Integration
```yaml
# .github/workflows/test.yml
name: Tests
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    services:
      mongodb:
        image: mongo:latest
        ports:
          - 27017:27017
      rabbitmq:
        image: rabbitmq:3-management
        ports:
          - 5672:5672
          - 15672:15672
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - run: cargo test --all-features
```

## Code Quality & Monitoring

### SonarQube Integration

Project ini terintegrasi dengan SonarQube untuk code quality analysis dan monitoring.

#### SonarQube Dashboard
🔗 **Live Dashboard**: https://sonarqube.jatismobile.com/dashboard?id=learning-mahen

#### Menjalankan SonarQube Analysis

```bash
# Check SonarQube setup
./scripts/sonar.sh check

# Generate coverage reports only
./scripts/sonar.sh coverage

# Run full analysis dengan coverage
./scripts/sonar.sh full

# Run basic SonarQube analysis
./scripts/sonar.sh
```

#### SonarQube Metrics yang Dimonitor

**📊 Code Coverage**
- Unit test coverage percentage
- Line coverage analysis
- Branch coverage analysis

**🔍 Code Quality**
- Code smells detection
- Maintainability rating
- Technical debt analysis

**🛡️ Security**
- Security vulnerabilities
- Security hotspots
- OWASP compliance

**🐛 Reliability**
- Bug detection
- Code reliability rating
- Error-prone patterns

#### Prerequisites untuk SonarQube

```bash
# Install SonarQube Scanner
# macOS
brew install sonar-scanner

# Ubuntu/Debian  
sudo apt-get install sonar-scanner

# Manual installation
# Download dari: https://docs.sonarqube.org/latest/analysis/scan/sonarscanner/
```

#### SonarQube Configuration

File konfigurasi utama: `sonar-project.properties`

```properties
sonar.projectKey=learning-mahen
sonar.projectName=Rust API - Event-Driven Architecture
sonar.host.url=https://sonarqube.jatismobile.com
sonar.sources=src
sonar.tests=tests
```

#### CI/CD Integration

Project menggunakan GitHub Actions untuk automated testing dan SonarQube analysis:

```yaml
# .github/workflows/ci.yml
name: CI/CD with SonarQube
on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    services:
      mongodb: # MongoDB service
      rabbitmq: # RabbitMQ service
    steps:
      - name: Run tests dengan coverage
      - name: SonarQube analysis
      - name: Quality gate check
```

**🔄 Workflow Triggers:**
- Push ke main/master/develop branches
- Pull requests ke main/master
- Manual trigger untuk testing

**📋 CI/CD Pipeline:**
1. **Test Execution** - Run unit & integration tests
2. **Coverage Generation** - Generate code coverage reports  
3. **Quality Analysis** - SonarQube code quality scan
4. **Security Audit** - Cargo security audit
5. **Quality Gate** - SonarQube quality gate check

### RabbitMQ Management UI
Akses http://localhost:15672 (username: `guest`, password: `guest`) untuk:
- 📊 Monitor queue metrics
- 👀 View messages in queue
- 📈 Check consumer performance
- ⚠️ Debug connection issues

### Logs
Consumer menggunakan structured logging:
```
📨 Received message: {...}
🎉 User created event: User ID: xyz
✅ Message processed successfully
❌ Failed to process message: error details
```