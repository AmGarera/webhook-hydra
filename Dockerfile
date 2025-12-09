# Build stage
FROM rust:1.75-alpine AS builder

# Install build dependencies
RUN apk add --no-cache musl-dev

# Create app directory
WORKDIR /app

# Copy dependency files
COPY Cargo.toml ./

# Create dummy main to build dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy source code
COPY src ./src

# Build the application
RUN touch src/main.rs && \
    cargo build --release

# Runtime stage
FROM alpine:latest

# Install runtime dependencies
RUN apk add --no-cache ca-certificates

# Create app directory
WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/webhook-multiplexer /app/webhook-multiplexer

# Copy static files
COPY static ./static

# Expose port
EXPOSE 8080

# Run the application
CMD ["/app/webhook-multiplexer"]
