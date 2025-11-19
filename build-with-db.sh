#!/bin/bash

# Build script that sets up a PostgreSQL database for SQLx compile-time checks
# This script uses Docker Compose to ensure proper networking between containers

set -e

echo "🚀 Starting build process with database access..."

# Configuration
DB_NAME="notearama_build"
DB_USER="postgres"
DB_PASS="postgres"

# Clean up any existing containers
echo "🧹 Cleaning up any existing containers..."
docker-compose -f docker-compose.build.yml down -v 2>/dev/null || true

# Start the database using Docker Compose
echo "🐘 Starting PostgreSQL database..."
docker-compose -f docker-compose.build.yml up -d postgres-build

echo "⏳ Waiting for PostgreSQL to be ready..."
until docker-compose -f docker-compose.build.yml exec -T postgres-build pg_isready -U $DB_USER; do
  sleep 1
done

echo "✅ Database is ready!"

# Create the database if it doesn't exist
echo "🗄️ Creating database if it doesn't exist..."
docker-compose -f docker-compose.build.yml exec -T postgres-build createdb -U $DB_USER $DB_NAME 2>/dev/null || echo "Database already exists"

# Use the actual database from .env file
echo "📖 Reading DATABASE_URL from .env file..."
if [ -f "notearama-web/.env" ]; then
  export DATABASE_URL=$(grep "^DATABASE_URL=" notearama-web/.env | cut -d'=' -f2-)
  echo "✅ Using DATABASE_URL: $DATABASE_URL"
else
  echo "❌ .env file not found, using default database"
  export DATABASE_URL="postgresql://$DB_USER:$DB_PASS@localhost:5432/$DB_NAME"
fi

echo "🔄 Running database migrations..."
cd notearama-web
cargo sqlx migrate run

echo "🔨 Building Docker image..."
# Build the Docker image with the database URL
docker build \
  --build-arg DATABASE_URL="$DATABASE_URL" \
  -f Dockerfile.simple \
  -t notearama-web:debug-with-db .

echo "🧹 Cleaning up containers..."
docker-compose -f docker-compose.build.yml down -v

echo "✅ Build completed successfully!"
echo "📦 Image: notearama-web:debug-with-db"
