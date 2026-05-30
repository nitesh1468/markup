# Stage 1: Build the application
FROM rust:1.95-slim AS builder

WORKDIR /Users/niteshchandra/Dev/Rust/Projects/markup
COPY . .

# Build for release to optimize the binary
RUN cargo build --release

# Stage 2: Final runtime image
FROM ubuntu:24.04

# Install necessary runtime dependencies (e.g., SSL for web apps)
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Copy the binary from the builder stage
COPY --from=builder /Users/niteshchandra/Dev/Rust/Projects/markup/target/release/markup /usr/local/bin/markup

# Run the binary
CMD ["markup"]
