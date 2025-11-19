# Docker Build Guide for Notearama Services

This guide provides instructions for building all Notearama services using the improved Dockerfiles that fix the `aws-lc-sys` compilation issues.

## 🎯 Overview

All services now have two Dockerfile variants:
- **`Dockerfile.simple`**: Debug builds for development and testing
- **`Dockerfile.release`**: Release builds for production deployment

## 📋 Services

### 1. notearama-web (Main Web Service)
- **Ports**: 6001 (web), 10254 (metrics)
- **Location**: `notearama-web/`

### 2. notearama-admin (Admin Interface)
- **Ports**: 7020
- **Location**: `admin-server/notearama-admin/`

### 3. default-backend (Default Backend Service)
- **Ports**: 3001, 10254
- **Location**: `default-backend/`

### 4. notearama-mobile (Mobile API Service)
- **Ports**: 8001
- **Location**: `mobile-server/notearama-mobile/`

## 🚀 Build Instructions

### Option 1: Build with Database Access (Recommended)

This approach provides a real database during build for SQLx compile-time checks:

```bash
# Build notearama-web with database access
./build-with-db.sh

# For other services, you can use the same approach:
# 1. Start a PostgreSQL container
# 2. Run migrations
# 3. Build with DATABASE_URL build arg
```

### Option 2: Traditional Builds (May have SQLx issues)

```bash
# notearama-web
cd notearama-web
#docker build -f Dockerfile.simple -t notearama-web:debug .
docker build -f Dockerfile.simple --build-arg DATABASE_URL="postgresql://doconnor:doconnor@host.docker.internal:5432/notearama" -t notearama-web:debug .

# notearama-admin
cd notearama-admin
#docker build -f Dockerfile.simple -t notearama-admin:debug .
docker build -f Dockerfile.simple --build-arg DATABASE_URL="postgresql://doconnor:doconnor@host.docker.internal:5432/notearama" -t notearama-admin:debug .

# # default-backend
# cd default-backend
# docker build -f Dockerfile.simple -t default-backend:debug .

# # notearama-mobile
# cd mobile-server/notearama-mobile
# docker build -f Dockerfile.simple -t notearama-mobile:debug .
```

### Production Builds (Release)

```bash
# notearama-web
cd notearama-web
docker build -f Dockerfile.release -t notearama-web:release .

# notearama-admin
cd admin-server/notearama-admin
docker build -f Dockerfile.release -t notearama-admin:release .

# # default-backend
# cd default-backend
# docker build -f Dockerfile.release -t default-backend:release .

# # notearama-mobile
# cd mobile-server/notearama-mobile
# docker build -f Dockerfile.release -t notearama-mobile:release .
```

## 🐳 Run Instructions

### Development Environment

```bash
# Start Redis (required for notearama-web)
## Figure out how you ran redis from homebrew.
#redis-server --daemonize yes

# Run all services
docker run -d \
-p 6001:6001 \
-p 10254:10254 \
--name notearama-web \
--add-host host.docker.internal:host-gateway \
--env-file .env \
-e DATABASE_URL="postgresql://doconnor:doconnor@host.docker.internal:5432/notearama" \
-e SQLX_DATABASE_URL="postgresql://postgres:postgres@localhost:5432/notearama" \
notearama-web:debug

#This one should be live reloading???
docker run -d \
--name notearama-web \
--add-host host.docker.internal:host-gateway \
--env-file .env \
-p 6001:6001 \
-p 10254:10254 \
-v $(pwd)/templates:/container/templates \
-v $(pwd)/static:/container/static \
-e DATABASE_URL="postgresql://doconnor:doconnor@host.docker.internal:5432/notearama" \
-e SQLX_DATABASE_URL="postgresql://postgres:postgres@localhost:5432/notearama" \
notearama-web:debug


# Run the Admin
docker run -d \
-p 7020:7020 \
-p 10255:10255 \
--name notearama-admin \
--add-host host.docker.internal:host-gateway \
--env-file .env \
-e DATABASE_URL="postgresql://doconnor:doconnor@host.docker.internal:5432/notearama" \
-e SQLX_DATABASE_URL="postgresql://postgres:postgres@localhost:5432/notearama" \
notearama-admin:debug

# docker run -d \
# -p 3001:3001 \
# -p 10254:10254 \
# --name default-backend \
# --add-host host.docker.internal:host-gateway \
# --env-file .env default-backend:debug

# docker run -d \
# -p 8001:8001 \
# --add-host host.docker.internal:host-gateway \
# --name notearama-mobile \
# --env-file .env notearama-mobile:debug


#docker run -d -p 7020:7020 --name notearama-admin notearama-admin:debug
#docker run -d -p 3001:3001 -p 10254:10254 --name default-backend default-backend:debug
#docker run -d -p 8001:8001 --name notearama-mobile notearama-mobile:debug
```

### Production Environment

```bash
# Run all services
docker run -d -p 6001:6001 -p 10254:10254 --env-file .env --name notearama-web notearama-web:release
docker run -d -p 7020:7020 -p 10255:10255 --env-file .env --name notearama-admin notearama-admin:release
# docker run -d -p 3001:3001 -p 10254:10254 --name default-backend default-backend:release
# docker run -d -p 8001:8001 --name notearama-mobile notearama-mobile:release
```

## 🔧 Key Improvements

### Fixed Issues
1. **`aws-lc-sys` compilation errors**: Resolved by using debug builds and proper environment variables
2. **GLIBC version mismatches**: Fixed by using Debian Bookworm instead of Alpine
3. **Musl cross-compilation issues**: Avoided by using native builds
4. **SQLx compile-time database connection errors**: Fixed by providing real database access during build

### Build Optimizations
- **Debug builds**: ~164MB binaries (with debug symbols)
- **Release builds**: ~15MB binaries (optimized and stripped)
- **Multi-stage builds**: Smaller final images
- **Proper dependency management**: All required build tools included

## 🧪 Testing

### Verify Services Are Running

```bash
# Test web endpoints
curl http://localhost:6001
curl http://localhost:7020
# curl http://localhost:3001
# curl http://localhost:8001

# Test metrics endpoints
curl http://localhost:10254/metrics for notearama-web
curl http://localhost:10255/metrics for notearama-admin
```

### Check Container Status

```bash
docker ps
docker logs <container-name>
```

## 📝 Notes

### Binary Names
- **mobile-server**: The binary is actually named `notearama-admin` (not `notearama-mobile`)
- This appears to be a copy/paste error in the original setup

### Dependencies
- **notearama-web**: Requires Redis running on localhost:6379
- **All services**: Use Debian Bookworm for runtime compatibility

### Environment Variables
- `AWS_LC_SYS_NO_ASM=1`: Required for debug builds
- `CC=gcc`: Uses GCC compiler
- `CMAKE_BUILD_TYPE=Release`: Sets CMake build type
- `DATABASE_URL`: Real PostgreSQL connection string for build-time SQLx checks

## 🚨 Troubleshooting

### Common Issues

1. **Port conflicts**: Make sure ports are not already in use
2. **Redis not running**: Start Redis before running notearama-web
3. **Permission issues**: Ensure Docker has proper permissions

### Cleanup

```bash
# Stop and remove containers
docker stop notearama-web notearama-admin default-backend notearama-mobile
docker rm notearama-web notearama-admin default-backend notearama-mobile

# Remove images
docker rmi notearama-web:debug notearama-admin:debug default-backend:debug notearama-mobile:debug
docker rmi notearama-web:release notearama-admin:release default-backend:release notearama-mobile:release
``` 