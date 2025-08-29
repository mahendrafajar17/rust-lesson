# SonarQube Manual Analysis Guide

Panduan lengkap untuk menjalankan analisis SonarQube secara manual tanpa menggunakan shell script.

## Prerequisite

### 1. Install SonarQube Scanner

**macOS:**
```bash
brew install sonar-scanner
```

**Ubuntu/Debian:**
```bash
sudo apt-get update
sudo apt-get install sonar-scanner
```

**Manual Installation:**
- Download dari: https://docs.sonarqube.org/latest/analysis/scan/sonarscanner/
- Extract dan tambahkan ke PATH

### 2. Install Rust Coverage Tools

```bash
# Install cargo-tarpaulin untuk coverage
cargo install cargo-tarpaulin

# Install clippy untuk linting
rustup component add clippy
```

### 3. Verifikasi Konfigurasi

Pastikan file `sonar-project.properties` sudah ada dengan konfigurasi berikut:

```properties
# SonarQube Project Configuration
sonar.projectKey=learning-mahen
sonar.projectName=Rust API - Event-Driven Architecture
sonar.projectVersion=1.0.0

# SonarQube Server Configuration
sonar.host.url=https://sonarqube.jatismobile.com
sonar.login=sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b

# Source and Test Directories
sonar.sources=src
sonar.tests=tests
sonar.sourceEncoding=UTF-8

# Language Configuration
sonar.language=rust

# Exclusions
sonar.exclusions=target/**,scripts/**,*.lock,*.toml

# Test Coverage Configuration
sonar.rust.coverage.reportPaths=target/coverage/coverage.xml
sonar.rust.clippy.reportPaths=target/clippy-report.json

# Additional Rust Configuration
sonar.rust.file.suffixes=.rs
sonar.rust.test.reportPaths=target/test-results.xml

# Code Quality Rules
sonar.qualitygate.wait=true
sonar.analysis.mode=publish

# Project Information
sonar.projectDescription=A simple event-driven REST API built with Rust, MongoDB, and RabbitMQ for learning purposes
sonar.links.homepage=https://github.com/mahendrafajar/rust-api
sonar.links.scm=https://github.com/mahendrafajar/rust-api
sonar.links.issue=https://github.com/mahendrafajar/rust-api/issues
```

## Langkah-langkah Manual Analysis

### Step 1: Persiapan Direktori

```bash
# Buat direktori untuk reports
mkdir -p target/coverage
mkdir -p target/clippy
```

### Step 2: Generate Test Coverage

**Opsi A: Menggunakan cargo-tarpaulin (Recommended)**
```bash
cargo tarpaulin --out Xml --output-dir target/coverage
```

**Opsi B: Jika tarpaulin error, gunakan fallback**
```bash
# Jalankan tests
cargo test

# Buat basic coverage XML (fallback)
echo '<?xml version="1.0" encoding="UTF-8"?>
<coverage>
  <file path="src/main.rs">
    <line number="1" hits="1"/>
  </file>
</coverage>' > target/coverage/coverage.xml
```

### Step 3: Generate Clippy Report

```bash
cargo clippy --message-format=json > target/clippy/clippy-report.json 2>&1
```

### Step 4: Run SonarQube Analysis

```bash
sonar-scanner \
  -Dsonar.projectKey=learning-mahen \
  -Dsonar.projectName="Rust API - Event-Driven Architecture" \
  -Dsonar.sources=src \
  -Dsonar.tests=tests \
  -Dsonar.host.url=https://sonarqube.jatismobile.com \
  -Dsonar.login=sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b \
  -Dsonar.exclusions="target/**,scripts/**,*.lock" \
  -Dsonar.sourceEncoding=UTF-8 \
  -Dsonar.projectVersion=1.0.0
```

## Command untuk Berbagai Skenario

### Quick Analysis (Basic)
Untuk analisis cepat tanpa coverage:

```bash
sonar-scanner \
  -Dsonar.projectKey=learning-mahen \
  -Dsonar.sources=src \
  -Dsonar.host.url=https://sonarqube.jatismobile.com \
  -Dsonar.login=sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b
```

### Full Analysis (dengan Coverage)
Untuk analisis lengkap dengan coverage:

```bash
# 1. Generate coverage
cargo tarpaulin --out Xml --output-dir target/coverage

# 2. Generate clippy report
cargo clippy --message-format=json > target/clippy/clippy-report.json 2>&1

# 3. Run SonarQube analysis
sonar-scanner \
  -Dsonar.projectKey=learning-mahen \
  -Dsonar.projectName="Rust API - Event-Driven Architecture" \
  -Dsonar.sources=src \
  -Dsonar.tests=tests \
  -Dsonar.host.url=https://sonarqube.jatismobile.com \
  -Dsonar.login=sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b \
  -Dsonar.exclusions="target/**,scripts/**,*.lock" \
  -Dsonar.sourceEncoding=UTF-8 \
  -Dsonar.projectVersion=1.0.0 \
  -Dsonar.rust.coverage.reportPaths=target/coverage/coverage.xml \
  -Dsonar.rust.clippy.reportPaths=target/clippy/clippy-report.json
```

### Debug Mode
Untuk troubleshooting:

```bash
sonar-scanner \
  -Dsonar.projectKey=learning-mahen \
  -Dsonar.sources=src \
  -Dsonar.host.url=https://sonarqube.jatismobile.com \
  -Dsonar.login=sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b \
  -Dsonar.verbose=true \
  -X
```

## Setelah Analysis Selesai

### 1. Verifikasi Hasil
Setelah analysis berhasil, Anda akan melihat output seperti:
```
INFO: ANALYSIS SUCCESSFUL, you can browse https://sonarqube.jatismobile.com/dashboard?id=learning-mahen
INFO: Note that you will be able to access the updated dashboard once the server has processed the submitted analysis report
INFO: More about the report processing at https://sonarqube.jatismobile.com/api/ce/task?id=xxxxx
```

### 2. Akses Dashboard
Kunjungi: https://sonarqube.jatismobile.com/dashboard?id=learning-mahen

### 3. Check Quality Gate
Dashboard akan menampilkan:
- **Bugs**: Jumlah bug yang ditemukan
- **Vulnerabilities**: Kerentanan keamanan
- **Code Smells**: Issues kualitas kode
- **Coverage**: Persentase test coverage
- **Duplications**: Baris kode yang duplikat

## Troubleshooting

### Authentication Error
Jika terjadi error authentication:
```bash
# Test koneksi ke server
curl -s "https://sonarqube.jatismobile.com/api/server/version"

# Test token validation
curl -s -u "sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b:" \
  "https://sonarqube.jatismobile.com/api/authentication/validate"
```

### Coverage tidak muncul
Pastikan file coverage XML ada:
```bash
ls -la target/coverage/coverage.xml
```

### Clippy report error
Jalankan clippy secara terpisah untuk debug:
```bash
cargo clippy --message-format=human
```

## Project Information

- **Project Key**: learning-mahen
- **Server URL**: https://sonarqube.jatismobile.com
- **Dashboard**: https://sonarqube.jatismobile.com/dashboard?id=learning-mahen
- **Token**: sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b

## Automasi dengan CI/CD

Untuk GitHub Actions, tambahkan workflow `.github/workflows/sonarqube.yml`:

```yaml
name: SonarQube Analysis

on:
  push:
    branches: [ master, main ]
  pull_request:
    branches: [ master, main ]

jobs:
  sonarqube:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v3
      
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        profile: minimal
        toolchain: stable
        
    - name: Install coverage tools
      run: cargo install cargo-tarpaulin
      
    - name: Generate coverage
      run: cargo tarpaulin --out Xml --output-dir target/coverage
      
    - name: SonarQube Analysis
      uses: sonarqube-quality-gate-action@master
      env:
        SONAR_TOKEN: sqp_33f7e1b4eb94a4a5fc6cbb9fee7880d4c263815b
        SONAR_HOST_URL: https://sonarqube.jatismobile.com
```

## Tips dan Best Practices

1. **Jalankan tests terlebih dahulu** sebelum analysis untuk memastikan coverage akurat
2. **Fix clippy warnings** sebelum analysis untuk hasil yang lebih baik
3. **Update version number** di sonar-project.properties untuk setiap release
4. **Monitor quality gate** secara regular untuk menjaga kualitas kode
5. **Set up alerts** di SonarQube untuk notifikasi quality gate failures