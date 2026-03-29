-- Create transactions table
CREATE TABLE IF NOT EXISTS transactions (
    id SERIAL PRIMARY KEY,
    hash VARCHAR(66) UNIQUE NOT NULL,
    contract_address VARCHAR(42) NOT NULL,
    from_address VARCHAR(42) NOT NULL,
    to_address VARCHAR(42) NOT NULL,
    value NUMERIC(30, 18) NOT NULL,
    gas_price NUMERIC(30, 0),
    gas_used INTEGER,
    block_number BIGINT NOT NULL,
    timestamp TIMESTAMP NOT NULL,
    is_error BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create indexes
CREATE INDEX idx_transactions_contract ON transactions(contract_address);
CREATE INDEX idx_transactions_hash ON transactions(hash);
CREATE INDEX idx_transactions_timestamp ON transactions(timestamp DESC);
CREATE INDEX idx_transactions_block ON transactions(block_number DESC);
CREATE INDEX idx_transactions_from ON transactions(from_address);
CREATE INDEX idx_transactions_to ON transactions(to_address);

-- Add foreign key
ALTER TABLE transactions 
ADD CONSTRAINT fk_contract 
FOREIGN KEY (contract_address) 
REFERENCES contracts(address) 
ON DELETE CASCADE;
