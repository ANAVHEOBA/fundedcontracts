#!/bin/bash

# API Testing Script for Funded Contracts API
# Usage: ./test_api.sh

BASE_URL="http://localhost:3000"

echo "🧪 Testing Funded Contracts API"
echo "================================"
echo ""

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m' # No Color

test_endpoint() {
    local name=$1
    local endpoint=$2
    
    echo -n "Testing $name... "
    response=$(curl -s -w "\n%{http_code}" "$BASE_URL$endpoint")
    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | sed '$d')
    
    if [ "$http_code" -eq 200 ]; then
        echo -e "${GREEN}✓ PASS${NC} (HTTP $http_code)"
        echo "$body" | jq -C '.' 2>/dev/null || echo "$body"
    else
        echo -e "${RED}✗ FAIL${NC} (HTTP $http_code)"
        echo "$body"
    fi
    echo ""
}

# Test all endpoints
test_endpoint "Health Check" "/health"
test_endpoint "List Contracts" "/api/contracts?limit=5"
test_endpoint "List Contracts with Filter" "/api/contracts?min_balance=1000&limit=10"
test_endpoint "Get Specific Contract" "/api/contracts/0xde0b295669a9fd93d5f28d9ec85e40f4cb697bae"
test_endpoint "Top Funded Contracts" "/api/analytics/top-funded?limit=10"
test_endpoint "Most Active Contracts" "/api/analytics/most-active?min_transactions=0&limit=5"
test_endpoint "Funding Trends" "/api/analytics/trends?days=30"
test_endpoint "Recently Funded" "/api/analytics/recently-funded?min_balance=1"
test_endpoint "Funding Sources" "/api/analytics/funding-sources?min_balance=10"

echo "================================"
echo "✨ Testing Complete!"
