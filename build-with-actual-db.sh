#!/bin/bash

# Build script that uses the actual database from .env file
# This script reads the DATABASE_URL from .env and builds with real database access

set -e

echo "🚀 Starting build process with actual database..."

# Check if .env file exists
if [ ! -f "notearama-web/.env" ]; then
  echo "❌ .env file not found in notearama-web directory"
  exit 1
fi

# Read DATABASE_URL from .env file
export DATABASE_URL=$(grep "^DATABASE_URL=" notearama-web/.env | cut -d'=' -f2-)
echo "✅ Using DATABASE_URL: $DATABASE_URL"

# Test database connection
echo "🔍 Testing database connection..."
cd notearama-web
if ! cargo sqlx migrate info > /dev/null 2>&1; then
  echo "❌ Cannot connect to database. Please check:"
  echo "   - Database is running"
  echo "   - DATABASE_URL is correct in .env file"
  echo "   - Database credentials are valid"
  exit 1
fi

echo "✅ Database connection successful!"

# Run migrations
echo "🔄 Running database migrations..."
cargo sqlx migrate run

# Build Docker image
echo "🔨 Building Docker image..."
docker build \
  --build-arg DATABASE_URL="$DATABASE_URL" \
  -f Dockerfile.simple \
  -t notearama-web:debug-actual-db .

echo "✅ Build completed successfully!"
echo "📦 Image: notearama-web:debug-actual-db"
