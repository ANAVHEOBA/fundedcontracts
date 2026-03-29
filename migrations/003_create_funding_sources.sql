-- Create funding sources table (aggregated data)
CREATE TABLE IF NOT EXISTS funding_sources (
    id SERIAL PRIMARY KEY,
    contract_address VARCHAR(42) NOT NULL,
    funder_address VARCHAR(42) NOT NULL,
    total_funded NUMERIC(30, 18) NOT NULL DEFAULT 0,
    funding_count INTEGER NOT NULL DEFAULT 0,
    first_funding TIMESTAMP NOT NULL,
    last_funding TIMESTAMP NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    UNIQUE(contract_address, funder_address)
);

-- Create indexes
CREATE INDEX idx_funding_sources_contract ON funding_sources(contract_address);
CREATE INDEX idx_funding_sources_funder ON funding_sources(funder_address);
CREATE INDEX idx_funding_sources_total ON funding_sources(total_funded DESC);

-- Add foreign key
ALTER TABLE funding_sources 
ADD CONSTRAINT fk_funding_contract 
FOREIGN KEY (contract_address) 
REFERENCES contracts(address) 
ON DELETE CASCADE;

-- Create updated_at trigger
CREATE TRIGGER update_funding_sources_updated_at BEFORE UPDATE
    ON funding_sources FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
