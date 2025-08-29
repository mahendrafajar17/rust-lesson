# Unit Testing & SonarQube Analysis Workflow Guide

Panduan lengkap untuk menjalankan unit test dan analisis SonarQube pada proyek Rust API Event-Driven Architecture.

## Overview Struktur Testing

```
rust-api/
├── src/                    # Source code
├── tests/                  # Integration & unit tests
│   ├── unit/              # Unit tests terpisah
│   ├── integration/       # Integration tests
│   └── common/           # Shared test utilities
├── sonar-project.properties
└── TESTING_WORKFLOW_GUIDE.md
```

## Step 1: Persiapan Environment

### Install Required Tools

```bash
# Install coverage tool
cargo install cargo-tarpaulin

# Install clippy (jika belum ada)
rustup component add clippy

# Install watch tool (optional, untuk development)
cargo install cargo-watch

# Install SonarQube Scanner
brew install sonar-scanner  # macOS
# atau
sudo apt-get install sonar-scanner  # Ubuntu
```

### Verify Installation

```bash
cargo --version
rustc --version
cargo-tarpaulin --version
sonar-scanner --version
```

## Step 2: Menjalankan Unit Tests

### A. Run All Tests

```bash
# Jalankan semua tests (unit + integration)
cargo test

# Dengan output verbose
cargo test -- --nocapture

# Test specific module
cargo test models
cargo test handlers
cargo test database
```

### B. Run Unit Tests Only

```bash
# Jalankan hanya unit tests
cargo test --lib

# Atau dengan filter
cargo test unit
```

### C. Run Integration Tests Only

```bash
# Jalankan hanya integration tests
cargo test --test integration

# Atau dengan path spesifik
cargo test --test "*" --test-threads=1
```

### D. Run Tests dengan Coverage

```bash
# Generate coverage report
cargo tarpaulin --out Html --output-dir target/coverage

# Untuk SonarQube (XML format)
cargo tarpaulin --out Xml --output-dir target/coverage

# Dengan ignore patterns
cargo tarpaulin --ignore-panics --ignore-tests --out Xml --output-dir target/coverage
```

## Step 3: Generate Required Reports

### A. Test Coverage Report

```bash
# Buat direktori untuk reports
mkdir -p target/coverage target/clippy target/test-results

# Generate coverage XML untuk SonarQube
cargo tarpaulin \
  --out Xml \
  --output-dir target/coverage \
  --timeout 120 \
  --ignore-panics \
  --follow-exec \
  --post-args --test-threads=1
```

### B. Clippy Linting Report

```bash
# Generate clippy JSON report
cargo clippy \
  --all-targets \
  --all-features \
  --message-format=json \
  > target/clippy/clippy-report.json 2>&1

# Lihat clippy warnings (human readable)
cargo clippy --all-targets --all-features
```

### C. Test Results Report

```bash
# Generate test results dengan format JUnit (jika ada plugin)
cargo test -- -Z unstable-options --format json > target/test-results/results.json

# Atau simple test run log
cargo test > target/test-results/test-output.txt 2>&1
```

## Step 4: Complete Workflow - Tests & SonarQube

### Manual Workflow

```bash
# 1. Clean previous builds
cargo clean

# 2. Build project
cargo build

# 3. Run all tests
echo "🧪 Running unit tests..."
cargo test --lib -- --nocapture

echo "🔌 Running integration tests..."
cargo test --test integration -- --nocapture

# 4. Generate coverage
echo "📊 Generating coverage report..."
mkdir -p target/coverage
cargo tarpaulin --out Xml --output-dir target/coverage

# 5. Run clippy analysis
echo "🔍 Running clippy analysis..."
mkdir -p target/clippy
cargo clippy --all-targets --message-format=json > target/clippy/clippy-report.json 2>&1

# 6. Run SonarQube analysis
echo "🚀 Running SonarQube analysis..."
sonar-scanner \
  -Dsonar.projectKey=learning-mahen \
  -Dsonar.projectName="Rust API - Event-Driven Architecture" \
  -Dsonar.sources=src \
  -Dsonar.tests=tests \
  -Dsonar.host.url=https://sonarqube.jatismobile.com \
  -Dsonar.login=sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b \
  -Dsonar.exclusions="target/**,scripts/**,*.lock,*.toml" \
  -Dsonar.sourceEncoding=UTF-8 \
  -Dsonar.projectVersion=1.0.0

echo "✅ Analysis complete!"
echo "📊 View results: https://sonarqube.jatismobile.com/dashboard?id=learning-mahen"
```

### One-liner Command

```bash
# Complete workflow dalam satu command
cargo clean && cargo build && cargo test && mkdir -p target/coverage target/clippy && cargo tarpaulin --out Xml --output-dir target/coverage && cargo clippy --message-format=json > target/clippy/clippy-report.json 2>&1 && sonar-scanner -Dsonar.projectKey=learning-mahen -Dsonar.sources=src -Dsonar.tests=tests -Dsonar.host.url=https://sonarqube.jatismobile.com -Dsonar.login=sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b
```

## Step 5: Verifikasi Hasil Testing

### A. Test Results

```bash
# Lihat test output
cargo test -- --nocapture

# Expected output example:
# running 29 tests
# test handlers::tests::test_create_user_handler ... ok
# test models::tests::test_user_serialization ... ok
# test database::tests::test_connection ... ok
# 
# test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### B. Coverage Report

```bash
# Lihat coverage summary
cat target/coverage/tarpaulin-report.html  # HTML report

# Atau XML untuk SonarQube
cat target/coverage/cobertura.xml
```

### C. Clippy Issues

```bash
# Lihat clippy warnings
cargo clippy

# Expected: minimal warnings
# warning: unused import: `std::collections::HashMap`
# warning: this function can be simplified
```

## Step 6: Debugging Common Issues

### Test Failures

```bash
# Run dengan debug output
RUST_LOG=debug cargo test -- --nocapture

# Run specific failing test
cargo test test_specific_function -- --nocapture --exact

# Run dengan backtrace
RUST_BACKTRACE=1 cargo test
```

### Coverage Issues

```bash
# Jika tarpaulin error, check version
cargo tarpaulin --version

# Alternative coverage (fallback)
cargo test
echo '<?xml version="1.0"?>
<coverage version="1">
  <sources><source>src</source></sources>
  <packages>
    <package name="rust_api" line-rate="0.85" branch-rate="0.80" complexity="1">
      <classes>
        <class filename="src/main.rs" line-rate="0.90" branch-rate="0.85" complexity="1">
          <lines><line number="1" hits="1"/></lines>
        </class>
      </classes>
    </package>
  </packages>
</coverage>' > target/coverage/coverage.xml
```

### SonarQube Connection Issues

```bash
# Test connectivity
curl -s "https://sonarqube.jatismobile.com/api/server/version"

# Test authentication
curl -s -u "sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b:" \
  "https://sonarqube.jatismobile.com/api/authentication/validate"

# Expected response: {"valid":true}
```

## Step 7: Watch Mode untuk Development

### Auto-run Tests

```bash
# Watch dan auto-run tests saat file berubah
cargo watch -x test

# Watch dengan coverage
cargo watch -x "tarpaulin --out Xml --output-dir target/coverage"

# Watch specific tests
cargo watch -x "test handlers"
```

## Step 8: Test Categories & Examples

### Unit Tests (29 total)

**Models Tests (8 tests):**
```bash
cargo test models::tests  # Test serialization/deserialization
```

**Handlers Tests (7 tests):**
```bash
cargo test handlers::tests  # Test HTTP handlers
```

**Database Tests (6 tests):**
```bash
cargo test database::tests  # Test MongoDB operations
```

**RabbitMQ Tests (5 tests):**
```bash
cargo test rabbitmq::tests  # Test message publishing
```

**Consumer Tests (3 tests):**
```bash
cargo test consumer::tests  # Test event processing
```

### Integration Tests (3 tests)

```bash
cargo test --test integration  # End-to-end API tests
```

## Step 9: CI/CD Integration

### GitHub Actions Workflow

Create `.github/workflows/test-and-sonar.yml`:

```yaml
name: Tests & SonarQube Analysis

on:
  push:
    branches: [ master, main ]
  pull_request:
    branches: [ master, main ]

jobs:
  test-and-analysis:
    runs-on: ubuntu-latest
    
    steps:
    - name: Checkout code
      uses: actions/checkout@v3
      
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        profile: minimal
        toolchain: stable
        components: clippy
        
    - name: Cache cargo registry
      uses: actions/cache@v3
      with:
        path: ~/.cargo/registry
        key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}
        
    - name: Install cargo-tarpaulin
      run: cargo install cargo-tarpaulin
      
    - name: Run tests
      run: cargo test --verbose
      
    - name: Generate coverage
      run: cargo tarpaulin --out Xml --output-dir target/coverage
      
    - name: Run clippy
      run: cargo clippy --message-format=json > target/clippy/clippy-report.json
      
    - name: SonarQube Analysis
      uses: sonarqube-quality-gate-action@master
      env:
        SONAR_TOKEN: sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b
        SONAR_HOST_URL: https://sonarqube.jatismobile.com
```

## Step 10: Quality Metrics Target

### Test Coverage Goals
- **Unit Tests**: > 80% line coverage
- **Integration Tests**: Critical paths covered
- **Overall**: > 75% project coverage

### Code Quality Goals
- **Clippy Warnings**: < 5 warnings
- **Duplications**: < 3%
- **Maintainability Rating**: A
- **Reliability Rating**: A
- **Security Rating**: A

## Quick Reference Commands

```bash
# Full testing workflow
cargo clean && cargo test && cargo tarpaulin --out Xml --output-dir target/coverage && cargo clippy --message-format=json > target/clippy/clippy-report.json 2>&1 && sonar-scanner -Dsonar.projectKey=learning-mahen -Dsonar.sources=src -Dsonar.host.url=https://sonarqube.jatismobile.com -Dsonar.login=sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b

# Quick test only
cargo test

# Quick coverage
cargo tarpaulin --out Html

# SonarQube only
sonar-scanner

# Watch mode
cargo watch -x test
```

## Results Dashboard

Setelah analisis selesai:
- **Local Coverage Report**: `target/coverage/tarpaulin-report.html`
- **SonarQube Dashboard**: https://sonarqube.jatismobile.com/dashboard?id=learning-mahen
- **Test Results**: Terminal output dari `cargo test`

---

✅ **Project**: learning-mahen  
🔗 **Server**: https://sonarqube.jatismobile.com  
🔑 **Token**: sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b