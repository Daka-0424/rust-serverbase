mod domain;
mod infra;

use actix_web::{get, web, App, HttpResponse, HttpServer, Responder};
use infra::database::DatabaseClient;
use infra::redis::RedisClient;

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello World")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 環境変数の読み込み
    dotenvy::dotenv().ok();
    
    // データベース接続
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "mysql://root:pass@db:3306/appdb".to_string());
    let db_client = DatabaseClient::new(&database_url)
        .await
        .expect("Failed to connect to database");
    
    println!("Database connected successfully");
    
    // Redis接続
    let redis_url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://redis:6379".to_string());
    
    let redis_client = RedisClient::new(&redis_url)
        .expect("Failed to create Redis client");
    
    // Redis接続テスト
    let mut redis_conn = redis_client.get_connection()
        .expect("Failed to connect to Redis");
    
    redis::cmd("PING")
        .query::<String>(&mut redis_conn)
        .expect("Failed to ping Redis");
    
    println!("Redis connected successfully");
    
    println!("Starting server at http://0.0.0.0:8000");
    
    let db_connection = db_client.get_connection().clone();
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db_connection.clone()))
            .app_data(web::Data::new(redis_client.clone()))
            .service(hello)
    })
    .bind("0.0.0.0:8000")?
    .run()
    .await
}
