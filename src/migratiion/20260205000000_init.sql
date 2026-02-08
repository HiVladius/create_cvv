CREATE TABLE IF NOT EXISTS cvv_codes (
    id UUID PRIMARY KEY,
    user_id VARCHAR(255) NOT NULL,
    cvv_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    db_expires_at TIMESTAMPTZ NOT NULL,
    is_valid BOOLEAN NOT NULL DEFAULT TRUE
);


CREATE INDEX idx_cvv_user_id ON cvv_codes(user_id);
CREATE INDEX idx_cvv_db_expires ON cvv_codes(db_expires_at);