mod models;
mod db;
mod handlers;

use actix_web::{web, App, HttpServer};
use sqlx::postgres::PgPoolOptions;
use dotenv::dotenv;
use std::env;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{info, error};


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    tracing_subscriber::fmt::init();


    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    
    let sched = JobScheduler::new().await.unwrap();
    let pool_clone = pool.clone();


    let cleanup_job = Job::new_async("0 0 * * * *", move |_uuid, _l| {
        let pool = pool_clone.clone();
        Box::pin(async move {
            info!("⏰ Iniciando limpieza programada...");
            match db::CvvService::cleanup_expired(&pool).await {
                Ok(deleted) => info!("✅ Limpieza completada. Registros eliminados: {}", deleted),
                Err(e) => error!("❌ Error en limpieza: {}", e),
            }
        })
    }).unwrap();
    
    // Agregar el trabajo al programador y arrancar el programador
    sched.add(cleanup_job).await.unwrap();
    sched.start().await.unwrap();

    //Servidor HTTP

    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("{}:{}", host, port);


    info!("🚀 Iniciando servidor en http://{}", addr);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route("/health", web::get().to(handlers::health))
            .service(
                web::scope("/api/cvv")
                    .route("/generate", web::post().to(handlers::generate))
                    .route("/validate", web::post().to(handlers::validate))
                    .route("/stats", web::get().to(handlers::stats))
            )
    })
    .bind(addr)?
    .run()
    .await?;

    Ok(())
}