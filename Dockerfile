# Step 1: High speed caching compiler profile
FROM rust:1.80-slim AS planner
WORKDIR /app
RUN cargo install cargo-chef
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM rust:1.80-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
RUN cargo install cargo-chef
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

# Step 2: Asset packaging matrix
COPY . .
RUN cargo build --release --bin game_admin_panel

# Step 3: Hardened minimalistic absolute execution workspace
FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates openssl && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/game_admin_panel .
COPY --from=builder /app/templates ./templates

ENV DATABASE_URL="postgres://postgres_admin:secure_hash@prod-db-pool:5432/game_analytics"
EXPOSE 8080
ENTRYPOINT ["./game_admin_panel"]
