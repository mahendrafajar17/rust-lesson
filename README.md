# Rust Learning Repository

Repositori pembelajaran bahasa pemrograman Rust dengan berbagai project dari level pemula hingga menengah.

## 📚 Struktur Project

### 1. hello_rust/
Project pertama "Hello World" untuk memulai perjalanan belajar Rust.

### 2. fundamental/
Program interaktif untuk mempelajari konsep-konsep dasar Rust:
- Variables dan Data Types
- Control Flow (if/else, loops, match)
- Functions dan Closures
- Ownership dan Borrowing
- Structs dan Enums

### 3. api/
API REST sederhana dengan event-driven architecture menggunakan:
- MongoDB sebagai database
- RabbitMQ untuk message queue
- Event consumer yang berjalan real-time
- Comprehensive testing suite
- SonarQube integration untuk code quality

## 🚀 Prerequisites

### Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Untuk Project API (Opsional)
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

## 🏃 Cara Menjalankan

### Fundamental Learning
```bash
cd fundamental/
cargo run
```

### Hello Rust
```bash
cd hello_rust/
cargo run
```

### API Project
```bash
cd api/
cargo run
```

## 📖 Learning Path

1. **Mulai dari hello_rust/** - Untuk memahami dasar-dasar Rust
2. **Lanjut ke fundamental/** - Untuk mempelajari konsep core Rust secara interaktif
3. **Explore api/** - Untuk mempelajari Rust dalam konteks web development

## 🧪 Testing

Setiap project memiliki test suite yang komprehensif:

```bash
# Test specific project
cd [project_name]/
cargo test

# Test dengan coverage (untuk API project)
cd api/
./scripts/test.sh coverage
```

## 🔍 Code Quality

API project terintegrasi dengan SonarQube untuk monitoring code quality:
- 🔗 **Dashboard**: https://sonarqube.jatismobile.com/dashboard?id=learning-mahen

## 📋 Features per Project

### Hello Rust
- ✅ Basic Rust syntax
- ✅ Cargo project structure

### Fundamental
- ✅ Interactive learning menu
- ✅ 5 core Rust concepts
- ✅ Hands-on examples
- ✅ Beginner-friendly explanations

### API Project
- ✅ RESTful CRUD operations
- ✅ MongoDB integration
- ✅ Event-driven architecture
- ✅ RabbitMQ message queue
- ✅ Real-time event processing
- ✅ Comprehensive test suite (29 tests)
- ✅ CI/CD with GitHub Actions
- ✅ Code quality monitoring

## 🛠️ Tech Stack

- **Language**: Rust 🦀
- **Web Framework**: Axum
- **Database**: MongoDB
- **Message Queue**: RabbitMQ
- **Testing**: Cargo test + custom scripts
- **Code Quality**: SonarQube
- **CI/CD**: GitHub Actions

## 🎯 Learning Objectives

Setelah menyelesaikan repositori ini, Anda akan memahami:

- ✅ Rust syntax dan ownership model
- ✅ Error handling dan pattern matching
- ✅ Async programming dengan Tokio
- ✅ Database integration
- ✅ Message queue patterns
- ✅ Testing strategies
- ✅ Code quality practices

## 📈 Next Steps

Setelah menguasai konsep-konsep dalam repo ini, lanjutkan dengan:
- Traits dan Generics
- Advanced error handling
- Web frameworks lain (Actix-web, Warp)
- GraphQL dengan Juniper
- WebAssembly (WASM)
- CLI applications dengan Clap

---

🦀 **Happy Learning Rust!**