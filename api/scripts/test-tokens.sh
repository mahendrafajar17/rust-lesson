#!/bin/bash

# Script untuk test semua token SonarQube yang tersedia

echo "🔍 Testing All SonarQube Tokens"
echo "================================"

# Define tokens array
declare -A tokens=(
    ["learning-ardian"]="sqp_20edbf144d908f6968fd1b34c84f6b44c71eec11"
    ["learning-mahen"]="sqp_a2131b2a4c53f4ba692c5e8d4e8982514fc5dd23"
    ["learning-irvan"]="sqp_54bd9f75317ea0abc36ef76e6a2fd87b044c10fe"
    ["learning-oksa"]="sqp_32af1fc7af6d520da40098fe25803738273a5e54"
    ["learning-syarif"]="sqp_4bc3384dda6259c2545ac910b902aeddbbd943d0"
    ["learning-faisol"]="sqp_65e69d7ce1c3a66a8476097a86fb6872f3b1db7a"
)

HOST="https://sonarqube.jatismobile.com"

echo "Testing connectivity to $HOST..."
if ! curl -s --head "$HOST" > /dev/null; then
    echo "❌ Cannot connect to SonarQube server"
    exit 1
fi
echo "✅ SonarQube server is reachable"
echo ""

# Test each token
for project in "${!tokens[@]}"; do
    token="${tokens[$project]}"
    echo "Testing: $project"
    echo "Token: ${token:0:10}...${token: -10}"
    
    # Test token with API call
    response=$(curl -s -w "%{http_code}" \
        -u "$token:" \
        "$HOST/api/authentication/validate" \
        -o /tmp/sonar_response.txt)
    
    if [ "$response" = "200" ]; then
        echo "✅ Token $project: VALID"
        
        # Try a simple analysis validation
        validation=$(curl -s -w "%{http_code}" \
            -u "$token:" \
            "$HOST/api/projects/search?projects=$project" \
            -o /tmp/sonar_project.txt)
            
        if [ "$validation" = "200" ]; then
            echo "✅ Project $project: EXISTS"
            echo "🎯 RECOMMENDED TOKEN: $project - $token"
            echo ""
            echo "To use this token, update sonar-project.properties:"
            echo "sonar.projectKey=$project"
            echo "sonar.login=$token"
            echo ""
            break
        else
            echo "⚠️  Project $project: May not exist or insufficient permissions"
        fi
    else
        echo "❌ Token $project: INVALID (HTTP $response)"
        if [ -f /tmp/sonar_response.txt ]; then
            echo "   Error: $(cat /tmp/sonar_response.txt)"
        fi
    fi
    echo ""
done

# Cleanup temp files
rm -f /tmp/sonar_response.txt /tmp/sonar_project.txt

echo "🔍 Token testing completed!"
echo ""
echo "If no token worked, please:"
echo "1. Check if tokens are expired (90-day validity)"
echo "2. Verify project exists in SonarQube dashboard"
echo "3. Contact SonarQube admin to regenerate tokens"