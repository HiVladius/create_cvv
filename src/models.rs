use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use uuid::Uuid;


#[derive(Debug, FromRow, Serialize)]
pub struct CvvCode {
    pub id: Uuid,
    pub user_id: String,
    #[serde(skip)] // No queremos enviar el hash nunca
    pub cvv_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub db_expires_at: DateTime<Utc>,
    pub is_valid: bool,
}

#[derive(Deserialize)]
pub struct GenerateRequest {
    pub user_id: String,
}

#[derive(Serialize)]
pub struct GenerateResponse {
    pub success: bool,
    pub cvv: String, // El código plano se devuelve solo una vez al crear
    pub expires_at: DateTime<Utc>,
    pub expires_in_seconds: i64,
}

#[derive(Deserialize)]
pub struct ValidateRequest {
    pub user_id: String,
    pub cvv: String,
}

#[derive(Serialize)]
pub struct ValidateResponse {
    pub success: bool,
    pub valid: bool,
    pub message: String,
}