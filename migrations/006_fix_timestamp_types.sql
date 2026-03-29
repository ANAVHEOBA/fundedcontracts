-- Fix timestamp types to use TIMESTAMPTZ instead of TIMESTAMP
-- This is required for compatibility with Rust's DateTime<Utc>

-- Drop views that depend on the contracts table
DROP VIEW IF EXISTS contract_funding_summary;
DROP VIEW IF EXISTS top_funded_contracts;
DROP VIEW IF EXISTS daily_funding_activity;

-- Alter timestamp columns to TIMESTAMPTZ
ALTER TABLE contracts 
    ALTER COLUMN created_at TYPE TIMESTAMPTZ USING created_at AT TIME ZONE 'UTC',
    ALTER COLUMN first_seen TYPE TIMESTAMPTZ USING first_seen AT TIME ZONE 'UTC',
    ALTER COLUMN last_updated TYPE TIMESTAMPTZ USING last_updated AT TIME ZONE 'UTC';

-- Also fix funding_sources and transactions tables
ALTER TABLE funding_sources
    ALTER COLUMN first_funding TYPE TIMESTAMPTZ USING first_funding AT TIME ZONE 'UTC',
    ALTER COLUMN last_funding TYPE TIMESTAMPTZ USING last_funding AT TIME ZONE 'UTC',
    ALTER COLUMN created_at TYPE TIMESTAMPTZ USING created_at AT TIME ZONE 'UTC',
    ALTER COLUMN updated_at TYPE TIMESTAMPTZ USING updated_at AT TIME ZONE 'UTC';

ALTER TABLE transactions
    ALTER COLUMN timestamp TYPE TIMESTAMPTZ USING timestamp AT TIME ZONE 'UTC',
    ALTER COLUMN created_at TYPE TIMESTAMPTZ USING created_at AT TIME ZONE 'UTC';

-- Recreate the views with correct column names
CREATE OR REPLACE VIEW top_funded_contracts AS
SELECT 
    address,
    balance,
    balance_usd,
    transaction_count,
    created_at,
    EXTRACT(DAY FROM NOW() - created_at) as age_days,
    last_updated
FROM contracts
WHERE balance > 0
ORDER BY balance DESC
LIMIT 100;

CREATE OR REPLACE VIEW daily_funding_activity AS
SELECT 
    DATE(timestamp) as date,
    COUNT(*) as transaction_count,
    SUM(value) as total_value,
    AVG(value) as avg_value,
    COUNT(DISTINCT to_address) as unique_contracts
FROM transactions
WHERE value > 0
GROUP BY DATE(timestamp)
ORDER BY date DESC;

CREATE OR REPLACE VIEW contract_funding_summary AS
SELECT 
    c.address,
    c.balance,
    c.transaction_count,
    COUNT(DISTINCT fs.funder_address) as unique_funders,
    SUM(fs.total_funded) as total_received,
    MAX(fs.last_funding) as last_funded
FROM contracts c
LEFT JOIN funding_sources fs ON c.address = fs.contract_address
GROUP BY c.address, c.balance, c.transaction_count;
