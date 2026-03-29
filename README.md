# Funded Contracts Scraper - Documentation

Complete architecture and implementation guide for building a high-performance system to discover and analyze funded smart contracts on Ethereum using Dune Analytics and Etherscan APIs, built with Rust.


## Tech Stack

- **Language**: Rust 🦀
- **Async Runtime**: Tokio
- **HTTP Client**: reqwest
- **Database**: PostgreSQL with SQLx
- **Cache**: Redis
- **APIs**: Dune Analytics + Etherscan
- **Web Framework**: Axum (for REST API)

## Why This Architecture?

### Dune Analytics
- Pre-indexed blockchain data (no raw parsing)
- SQL queries for complex analytics
- Bulk historical data extraction
- 100+ blockchains supported
- Decoded smart contract events

### Etherscan
- Real-time contract balances
- Latest transaction data
- Contract verification status
- Complementary to Dune's historical data

### Rust
- Memory safety without garbage collection
- Fearless concurrency with async/await
- Zero-cost abstractions
- Fast compilation and execution
- Strong type system prevents bugs

## Getting Started

```bash
# Clone and setup
git clone git@github.com:ANAVHEOBA/fundedcontracts.git
cd funded-contracts-scraper

# Copy environment template
cp .env.example .env
# Edit .env with your API keys

# Run database migrations
sqlx migrate run

# Build and run
cargo build --release
cargo run --release
```

---

All content rephrased for compliance with licensing restrictions.

Sources:
- [Blockchain ETL Pipelines](https://droomdroom.com/understanding-blockchain-etl-data-pipelines/)
- [Dune Analytics API](https://docs.dune.com/)
- [Etherscan API Documentation](https://docs.etherscan.io/)
- [Paradigm Spice (Dune Client)](https://github.com/paradigmxyz/spice)
