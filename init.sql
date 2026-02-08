CREATE EXTENSION IF NOT EXIST "uuid-ossp";

CREATE TABLE IF NOT EXISTS cvv_codes (
    id UUID PRIMARY KEY,
    user_id VARCHAR(255) NOT NULL,
    cvv_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    db_expires_at TIMESTAMPTZ NOT NULL,
    is_valid BOOLEAN NOT NULL DEFAULT TRUE 
)

-- Crear indices para optimizar consultas y limpieza

CREATE INDEX idx_cvv_user_id ON cvv_codes (user_id);
CREATE INDEX idx_cvv_expires_at ON cvv_codes (expires_at);

-- Mensaje de confirmación
DO $$
BEGIN
     RAISE NOTICE '✅ Base de datos CVV inicializada correctamente';
END $$;