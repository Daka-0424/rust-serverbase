# ビルドステージ
FROM rust:latest AS builder

WORKDIR /app

# 依存関係をキャッシュするため、まずCargo.tomlをコピー
COPY Cargo.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release 2>&1 || true
RUN rm -rf src

# 実際のソースコードをコピーしてビルド
COPY src ./src
RUN cargo build --release

# 実行ステージ
FROM debian:bookworm-slim

WORKDIR /app

# 必要なランタイムライブラリをインストール
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# ビルド成果物をコピー
COPY --from=builder /app/target/release/backend-server /app/backend-server

EXPOSE 8000

CMD ["/app/backend-server"]
