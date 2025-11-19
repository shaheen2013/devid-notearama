FROM debian:bullseye-slim

RUN apt-get update && \
    apt-get install -y clamav clamav-daemon curl && \
    rm -rf /var/lib/apt/lists/*

# Set up virus database
RUN mkdir -p /var/lib/clamav && chmod 777 /var/lib/clamav && \
    freshclam

# Configure clamd
COPY clamd.conf /etc/clamav/clamd.conf

EXPOSE 3310

CMD ["clamd", "--foreground=true"]
