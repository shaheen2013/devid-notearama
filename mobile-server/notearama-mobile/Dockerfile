####################################################################################################
## Builder
####################################################################################################
FROM rust:latest AS builder

RUN rustup target add x86_64-unknown-linux-musl
RUN apt update && apt install -y musl-tools musl-dev
RUN update-ca-certificates

# Create appuser
ENV USER=container
ENV UID=10003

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
RUN apk update && apk add --no-cache curl

####################################################################################################
## PRODUCTION
####################################################################################################
# FROM FROM gcr.io/distroless/base

# Import from builder.
COPY --from=builder /etc/passwd /etc/passwd
COPY --from=builder /etc/group /etc/group

WORKDIR /container

# Copy our build
COPY --from=builder /container/target/x86_64-unknown-linux-musl/release/notearama-mobile ./

# Copy templates
COPY --from=builder /container/templates ./templates

# Copy static assets
COPY --from=builder /container/static ./static

# Use an unprivileged user.
USER container:container

CMD ["/container/notearama-mobile"]