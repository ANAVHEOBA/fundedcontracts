-- Create contracts table
CREATE TABLE IF NOT EXISTS contracts (
    id SERIAL PRIMARY KEY,
    address VARCHAR(42) UNIQUE NOT NULL,
    balance NUMERIC(30, 18) NOT NULL DEFAULT 0,
    balance_usd NUMERIC(15, 2),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    first_seen TIMESTAMP NOT NULL DEFAULT NOW(),
    last_updated TIMESTAMP NOT NULL DEFAULT NOW(),
    transaction_count INTEGER DEFAULT 0,
    is_verified BOOLEAN DEFAULT FALSE,
    contract_name VARCHAR(255),
    compiler_version VARCHAR(50)
);

-- Create indexes
CREATE INDEX idx_contracts_balance ON contracts(balance DESC);
CREATE INDEX idx_contracts_address ON contracts(address);
CREATE INDEX idx_contracts_last_updated ON contracts(last_updated DESC);
CREATE INDEX idx_contracts_created_at ON contracts(created_at DESC);

-- Create updated_at trigger
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.last_updated = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_contracts_updated_at BEFORE UPDATE
    ON contracts FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
