# Funded Contracts Scraper - Documentation

Complete architecture and implementation guide for building a high-performance system to discover and analyze funded smart contracts on Ethereum using Dune Analytics and Etherscan APIs, built with Rust.

## Documentation Structure

1. **[01-overview.md](01-overview.md)** - Project overview, objectives, and tech stack
2. **[02-architecture.md](02-architecture.md)** - System architecture and component design
3. **[03-data-extraction.md](03-data-extraction.md)** - Dual API integration (Dune + Etherscan)
4. **[04-data-transformation.md](04-data-transformation.md)** - Data processing and validation
5. **[05-database-schema.md](05-database-schema.md)** - PostgreSQL database design
6. **[06-implementation-guide.md](06-implementation-guide.md)** - Step-by-step Rust implementation
7. **[07-analytics-queries.md](07-analytics-queries.md)** - Analytics queries and API endpoints
8. **[08-dune-integration.md](08-dune-integration.md)** - Dune Analytics API deep dive
9. **[09-final-architecture.md](09-final-architecture.md)** - ⭐ Complete system architecture with data flows

## Quick Start

1. **Start here**: Read [09-final-architecture.md](09-final-architecture.md) for the complete system design
2. Review [01-overview.md](01-overview.md) to understand the dual-API approach
3. Check [08-dune-integration.md](08-dune-integration.md) for Dune SQL queries and Rust client
4. Follow [06-implementation-guide.md](06-implementation-guide.md) to build the application
5. Use [07-analytics-queries.md](07-analytics-queries.md) for data insights

## Key Features

- **Dual API Strategy**: Dune for bulk historical data, Etherscan for real-time updates
- **High Performance**: Built with Rust for speed and safety
- **Async/Concurrent**: Tokio-based async runtime
- **Rate Limiting**: Smart rate limiting for both APIs
- **Scalable Database**: PostgreSQL with SQLx
- **Caching**: Redis for performance optimization
- **Type Safety**: Rust's type system prevents runtime errors

## Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- PostgreSQL 14+
- Redis 6+
- Dune Analytics API key ([get one here](https://dune.com/settings/api))
- Etherscan API key ([get one here](https://etherscan.io/apis))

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
git clone <your-repo>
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
