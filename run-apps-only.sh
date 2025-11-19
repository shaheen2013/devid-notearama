#!/bin/bash

# Script to build and run Notearama Web and Admin without PostgreSQL/Redis containers
# This assumes you have external PostgreSQL and Redis/Valkey running

echo "=== Notearama Apps Only Deployment ==="
echo "Building and starting notearama-web and notearama-admin..."
echo "Note: This requires external PostgreSQL and Redis/Valkey to be running"
echo ""

# Check if docker-compose is available
if ! command -v docker-compose &> /dev/null; then
    echo "Error: docker-compose not found. Please install docker-compose."
    exit 1
fi

# Build and start services
echo "Building and starting services..."
docker-compose -f docker-compose.apps-only.yml up --build -d

echo ""
echo "=== Services Started ==="
echo "Notearama Web: http://localhost:6001"
echo "Notearama Admin: http://localhost:7020"
echo ""
echo "To view logs:"
echo "  docker-compose -f docker-compose.apps-only.yml logs -f"
echo ""
echo "To stop services:"
echo "  docker-compose -f docker-compose.apps-only.yml down"
echo ""
echo "To rebuild and restart:"
echo "  docker-compose -f docker-compose.apps-only.yml up --build -d"
