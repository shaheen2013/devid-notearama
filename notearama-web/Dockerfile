####################################################################################################
## Builder
####################################################################################################
FROM rust:latest AS builder

# Install musl tools, openssl for musl, and necessary build tools
RUN rustup target add x86_64-unknown-linux-musl && \
    apt-get update && \
    apt-get install -y \
        musl-tools \
        musl-dev && \
    update-ca-certificates

# Set the linker path to find musl libraries.
ENV RUSTFLAGS="-C linker=rust-lld -C link-arg=-L/usr/x86_64-linux-musl/lib"

# Create appuser
ENV USER=container
ENV UID=10002

RUN adduser \
    --disabled-password \
    --gecos "" \
    --home "/nonexistent" \
    --shell "/sbin/nologin" \
    --no-create-home \
    --uid "${UID}" \
    "${USER}"


WORKDIR /container

COPY ./ .

RUN cargo build --target x86_64-unknown-linux-musl --release

####################################################################################################
## Final image
####################################################################################################

####################################################################################################
## DEVELOPMENT
####################################################################################################

# Local build
FROM alpine

# Add curl for debugging
RUN apk update && apk add --no-cache curl openssl-dev pkgconf bind-tools

####################################################################################################
## PRODUCTION
####################################################################################################
# FROM FROM gcr.io/distroless/cc

# Import from builder.
COPY --from=builder /etc/passwd /etc/passwd
COPY --from=builder /etc/group /etc/group

WORKDIR /container

# Copy our build
COPY --from=builder /container/target/x86_64-unknown-linux-musl/release/notearama-web ./

# Copy templates
COPY --from=builder /container/templates ./templates

# Copy static assets
COPY --from=builder /container/static ./static

EXPOSE 6001
EXPOSE 10254

# Use an unprivileged user.
USER container:container

CMD ["/container/notearama-web"]