-- Top funded contracts view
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

-- Daily funding activity view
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

-- Contract funding summary view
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
