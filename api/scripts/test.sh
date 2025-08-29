#!/bin/bash

# Script untuk menjalankan berbagai jenis test dengan mudah

echo "🧪 Rust API Test Runner"
echo "======================="

case "$1" in
    "unit")
        echo "🔧 Running unit tests only..."
        cargo test --test lib unit::
        ;;
    "integration")
        echo "🔗 Running integration tests only..."
        cargo test --test lib integration::
        ;;
    "models")
        echo "📊 Running models tests..."
        cargo test --test lib unit::models_test
        ;;
    "database")
        echo "🗄️ Running database tests..."
        cargo test --test lib unit::database_test
        ;;
    "rabbitmq")
        echo "🐰 Running RabbitMQ tests..."
        cargo test --test lib unit::rabbitmq_test
        ;;
    "handlers")
        echo "⚡ Running handlers tests..."
        cargo test --test lib unit::handlers_test
        ;;
    "verbose")
        echo "📝 Running all tests with verbose output..."
        cargo test -- --nocapture
        ;;
    "watch")
        echo "👀 Running tests in watch mode..."
        if command -v cargo-watch &> /dev/null; then
            cargo watch -x test
        else
            echo "❌ cargo-watch not installed. Install with:"
            echo "   cargo install cargo-watch"
            echo ""
            echo "🔄 Running tests once instead..."
            cargo test
        fi
        ;;
    "coverage")
        echo "📊 Running test coverage analysis..."
        if command -v cargo-tarpaulin &> /dev/null; then
            mkdir -p target/coverage
            cargo tarpaulin --out Html --out Xml --output-dir target/coverage
            echo "📈 Coverage reports generated:"
            echo "  - HTML: target/coverage/tarpaulin-report.html"
            echo "  - XML (SonarQube): target/coverage/cobertura.xml"
        else
            echo "❌ cargo-tarpaulin not installed. Install with:"
            echo "   cargo install cargo-tarpaulin"
            echo ""
            echo "🔄 Running tests instead..."
            cargo test
        fi
        ;;
    "bench")
        echo "⚡ Running benchmark tests..."
        cargo test --release -- --bench
        ;;
    *)
        echo "🚀 Running all tests..."
        cargo test
        echo ""
        echo "Available commands:"
        echo "  ./scripts/test.sh unit         - Unit tests only"
        echo "  ./scripts/test.sh integration  - Integration tests only"
        echo "  ./scripts/test.sh models       - Models tests only"
        echo "  ./scripts/test.sh database     - Database tests only"
        echo "  ./scripts/test.sh rabbitmq     - RabbitMQ tests only"
        echo "  ./scripts/test.sh handlers     - Handlers tests only"
        echo "  ./scripts/test.sh verbose      - All tests with output"
        echo "  ./scripts/test.sh watch        - Watch mode (requires cargo-watch)"
        echo "  ./scripts/test.sh coverage     - Test coverage (requires cargo-tarpaulin)"
        echo "  ./scripts/test.sh bench        - Benchmark tests"
        ;;
esac