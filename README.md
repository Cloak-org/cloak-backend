# Cloak Backend 🚀

The infrastructure layer for the Cloak protocol, providing transaction relaying and ledger indexing.

## Overview

`cloak-backend` is a high-performance Rust service designed to bridge the gap between user-generated ZK proofs and the Stellar blockchain. It ensures a seamless user experience by handling gas fees, indexing shielded state, and providing an API for the Cloak Dashboard.

## Core Services

- **Relayer:** Submits ZK-proof transactions to the Stellar network. By acting as the transaction submitter, the Relayer breaks the gas-fee link between a user's public wallet and their private actions.
- **Indexer:** Continuously monitors Soroban events to maintain an up-to-date Merkle Tree and Nullifier set in a local database for fast querying.
- **Metadata API:** Serves encrypted transaction history and "View Key" data to authorized clients.
- **Health Monitor:** Tracks the health of the Shielded Pool and network congestion.

## Tech Stack

- **Language:** Rust
- **Framework:** Axum / Tokio (Async)
- **Database:** PostgreSQL (with SQLx)
- **SDK:** Stellar Rust SDK
- **Metrics:** Prometheus/Grafana

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [PostgreSQL](https://www.postgresql.org/download/)
- [Docker](https://www.docker.com/) (optional, for local DB setup)

### Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/[YOUR-ORG]/cloak-backend.git
   cd cloak-backend
   ```

2. Set up your environment variables:
   ```bash
   cp .env.example .env
   # Edit .env with your database and Stellar Node credentials
   ```

3. Run the migrations:
   ```bash
   sqlx migrate run
   ```

4. Start the server:
   ```bash
   cargo run
   ```

## Contribution Guide

The backend is built for performance and reliability. We appreciate contributions that optimize throughput, improve indexing speed, or enhance the relayer's robustness.

- **Type Safety:** We make heavy use of Rust's type system. Ensure your contributions don't break existing abstractions.
- **Testing:** Unit tests and integration tests are required for all new features.
- **Documentation:** All API endpoints must be documented using OpenAPI/Swagger.

## License

Distributed under the Apache 2.0 License.

---

*Part of the Cloak Privacy Suite.*
