# Rust Backend Server

Actix-Webを使用したシンプルなRustバックエンドサーバー

## 機能

- localhost:8000で「Hello World」を表示

## 開発環境のセットアップ

### 方法1: VSCode DevContainerを使用（推奨）

1. VSCodeで「Remote-Containers: Reopen in Container」を実行
2. コンテナが起動し、依存関係が自動的にインストールされます
3. ターミナルで以下を実行:
   ```bash
   cargo run
   ```
4. ブラウザで http://localhost:8000 にアクセス

### 方法2: Docker Composeを使用

1. サーバーをビルドして起動:
   ```bash
   docker compose up --build
   ```
2. ブラウザで http://localhost:8000 にアクセス

### 方法3: ローカルで直接実行

1. Rustがインストールされていることを確認
2. 依存関係をビルド:
   ```bash
   cargo build
   ```
3. サーバーを起動:
   ```bash
   cargo run
   ```
4. ブラウザで http://localhost:8000 にアクセス

## プロジェクト構造

```
.
├── .devcontainer/         # VSCode DevContainer設定
│   ├── devcontainer.json
│   └── Dockerfile
├── src/
│   └── main.rs           # メインサーバーコード
├── Cargo.toml            # Rust依存関係設定
├── Dockerfile            # 本番用Dockerfile
└── docker-compose.yml    # Docker Compose設定
```

## 使用技術

- Rust 1.75
- Actix-Web 4.4
- Docker & Docker Compose
