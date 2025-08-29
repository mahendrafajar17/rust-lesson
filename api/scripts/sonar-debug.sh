#!/bin/bash

# Debug script untuk troubleshoot SonarQube authentication

echo "🔍 SonarQube Authentication Debug"
echo "================================="

HOST="https://sonarqube.jatismobile.com"
PROJECT="learning-mahen"
TOKEN="sqp_a2131b2a4c53f4ba692c5e8d4e8982514fc5dd23"

echo "Testing connection to: $HOST"
echo "Project: $PROJECT"
echo "Token: ${TOKEN:0:10}...${TOKEN: -10}"
echo ""

# Test 1: Basic connectivity
echo "1. Testing basic connectivity..."
if curl -s --connect-timeout 10 "$HOST" > /dev/null; then
    echo "✅ Server is reachable"
else
    echo "❌ Server is not reachable"
    exit 1
fi

# Test 2: API endpoint availability
echo ""
echo "2. Testing API endpoints..."
status=$(curl -s -w "%{http_code}" -o /dev/null "$HOST/api/server/version")
if [ "$status" = "200" ]; then
    echo "✅ API endpoints accessible"
    version=$(curl -s "$HOST/api/server/version")
    echo "   Server version: $version"
else
    echo "❌ API endpoints not accessible (HTTP $status)"
fi

# Test 3: Authentication with different methods
echo ""
echo "3. Testing authentication methods..."

# Method 1: Basic Auth with token as username
echo "   Method 1: Basic auth with token as username"
auth_result=$(curl -s -w "%{http_code}" -u "$TOKEN:" -o /tmp/auth1.txt "$HOST/api/authentication/validate")
echo "   HTTP Status: $auth_result"
if [ -f /tmp/auth1.txt ]; then
    echo "   Response: $(cat /tmp/auth1.txt)"
fi

# Method 2: Token parameter
echo "   Method 2: Token as parameter"
param_result=$(curl -s -w "%{http_code}" -o /tmp/auth2.txt "$HOST/api/authentication/validate?token=$TOKEN")
echo "   HTTP Status: $param_result"
if [ -f /tmp/auth2.txt ]; then
    echo "   Response: $(cat /tmp/auth2.txt)"
fi

# Method 3: Authorization header
echo "   Method 3: Authorization header"
header_result=$(curl -s -w "%{http_code}" -H "Authorization: Bearer $TOKEN" -o /tmp/auth3.txt "$HOST/api/authentication/validate")
echo "   HTTP Status: $header_result"
if [ -f /tmp/auth3.txt ]; then
    echo "   Response: $(cat /tmp/auth3.txt)"
fi

# Test 4: Try with sonar-scanner different parameter formats
echo ""
echo "4. Testing sonar-scanner parameter formats..."

echo "   Format 1: -Dsonar.login"
sonar-scanner \
    -Dsonar.projectKey=$PROJECT \
    -Dsonar.sources=src \
    -Dsonar.host.url=$HOST \
    -Dsonar.login=$TOKEN \
    -Dsonar.verbose=true \
    2>&1 | grep -E "(EXECUTION|authentication|authorized)" | head -3

echo ""
echo "   Format 2: -Dsonar.token"
sonar-scanner \
    -Dsonar.projectKey=$PROJECT \
    -Dsonar.sources=src \
    -Dsonar.host.url=$HOST \
    -Dsonar.token=$TOKEN \
    2>&1 | grep -E "(EXECUTION|authentication|authorized)" | head -3

# Cleanup
rm -f /tmp/auth*.txt

echo ""
echo "🔍 Debug completed!"
echo ""
echo "If all authentication methods fail, the token may be:"
echo "1. Expired (check 90-day validity)"
echo "2. Invalid for this server"
echo "3. Missing required permissions"
echo "4. Project 'learning-mahen' may not exist"
echo ""
echo "Recommended action:"
echo "- Contact SonarQube admin to verify token and project"
echo "- Generate a new token from SonarQube dashboard"