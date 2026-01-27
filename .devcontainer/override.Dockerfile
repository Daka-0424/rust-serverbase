FROM rust:latest

WORKDIR /app

# 開発に必要なツールをインストール
RUN apt-get update && apt-get install -y \
    git \
    curl \
    build-essential \
    pkg-config \
    cmake \
    clang \
    libssl-dev \
    zlib1g-dev \
    libzstd-dev \
    && rm -rf /var/lib/apt/lists/*

# rust-analyzerなどのツールをインストール
RUN rustup update && rustup component add rustfmt clippy

# Cargo のビルド出力をコンテナ内ローカルに分離（ホストマウントのファイルシステム問題回避）
ENV CARGO_TARGET_DIR=/root/.cargo-target
RUN mkdir -p /root/.cargo-target

# コンテナを起動したままにする
CMD ["sleep", "infinity"]
