use actix_web::{web, HttpResponse, Responder};
use crate::models::{GenerateRequest, ValidateRequest, ValidateResponse};
use crate::db::CvvService;
use sqlx::PgPool;

pub async fn generate(
    pool: web::Data<PgPool>,
    req: web::Json<GenerateRequest>,
) -> impl Responder {
    match CvvService::create_cvv(&pool, &req.user_id).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e})),
    }
}

pub async fn validate(
    pool: web::Data<PgPool>,
    req: web::Json<ValidateRequest>,
) -> impl Responder {
    match CvvService::validate_cvv(&pool, &req.user_id, &req.cvv).await {
        Ok(is_valid) => HttpResponse::Ok().json(ValidateResponse {
            success: true,
            valid: is_valid,
            message: if is_valid { "CVV válido".to_string() } else { "CVV inválido o expirado".to_string() },
        }),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e})),
    }
}

pub async fn health() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({"status": "ok", "service": "CVV Generator"}))
}

pub async fn stats(pool: web::Data<PgPool>) -> impl Responder {
    // Implementación simplificada de estadísticas
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM cvv_codes")
        .fetch_one(pool.get_ref())
        .await
        .unwrap_or(0);
        
    HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "total_records": count
    }))
}