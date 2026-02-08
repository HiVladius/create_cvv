use crate::models::{CvvCode, GenerateResponse};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::{Utc, Duration};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, PasswordVerifier, SaltString},
    Argon2, PasswordHash
};
use rand::Rng;

pub struct CvvService;

impl CvvService {
    fn generate_random_cvv() -> String {
        let mut rng = rand::thread_rng();
        format!("{:03}", rng.gen_range(0..1000))
    }

    fn hash_cvv(cvv: &str) -> Result<String, String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        argon2.hash_password(cvv.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| e.to_string())
    }

    pub async fn create_cvv(pool: &PgPool, user_id: &str) -> Result<GenerateResponse, String> {
        // 1. Invalidar CVVs anteriores
        sqlx::query("UPDATE cvv_codes SET is_valid = false WHERE user_id = $1 AND is_valid = true")
            .bind(user_id)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;

        // 2. Generar datos
        let plain_cvv = Self::generate_random_cvv();
        let cvv_hash = Self::hash_cvv(&plain_cvv)?;
        let now = Utc::now();
        let expires_at = now + Duration::minutes(4);
        let db_expires_at = now + Duration::hours(24);
        let id = Uuid::new_v4();

        // 3. Insertar
        sqlx::query(
            "INSERT INTO cvv_codes (id, user_id, cvv_hash, created_at, expires_at, db_expires_at, is_valid) VALUES ($1, $2, $3, $4, $5, $6, $7)"
        )
        .bind(id)
        .bind(user_id)
        .bind(&cvv_hash)
        .bind(now)
        .bind(expires_at)
        .bind(db_expires_at)
        .bind(true)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

        Ok(GenerateResponse {
            success: true,
            cvv: plain_cvv,
            expires_at,
            expires_in_seconds: 240,
        })
    }

    pub async fn validate_cvv(pool: &PgPool, user_id: &str, input_cvv: &str) -> Result<bool, String> {
        let record = sqlx::query_as::<_, CvvCode>(
            "SELECT * FROM cvv_codes WHERE user_id = $1 AND is_valid = true AND expires_at > $2 ORDER BY created_at DESC LIMIT 1"
        )
        .bind(user_id)
        .bind(Utc::now())
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;

        if let Some(code) = record {
            let parsed_hash = PasswordHash::new(&code.cvv_hash).map_err(|e| e.to_string())?;
            Ok(Argon2::default().verify_password(input_cvv.as_bytes(), &parsed_hash).is_ok())
        } else {
            Ok(false)
        }
    }

    pub async fn cleanup_expired(pool: &PgPool) -> Result<u64, String> {
        let result = sqlx::query::<sqlx::Postgres>("DELETE FROM cvv_codes WHERE db_expires_at < $1")
            .bind(Utc::now())
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;

        Ok(result.rows_affected())
    }
}