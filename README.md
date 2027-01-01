# ReLoop — Soroban Product Repair & Warranty Passport

ReLoop gives durable products a verifiable lifecycle record: product registration, warranty terms, authorized repair events and ownership transfers. Soroban is the source of truth for these state transitions.

## Current implementation

- One Rust Soroban contract with issuer and technician registries.
- Issuer-authorized product registration.
- Owner-authorized ownership transfer.
- Technician-authorized append-only repair records.
- Issuer-controlled warranty extensions and on-chain warranty status.
- Contract events for product, transfer, repair and warranty changes.
- Unit tests for registration, transfer and repair history.
- Stellar Testnet deployment script.

The frontend is a standalone React, TypeScript and Vite application in [`ReLoop-Protocol/reloop-frontend`](https://github.com/ReLoop-Protocol/reloop-frontend). The deployed app is [frontend-reloop.vercel.app](https://frontend-reloop.vercel.app/). It reads the deployed Testnet contract and supports wallet-authorized registration, ownership transfers, repair records and warranty extensions through Varial.

The deployed app and contract are for Stellar Testnet evaluation. They are not a Mainnet production service. Product reads and confirmed transactions use live public Testnet state.

The contract source repository is licensed under [Apache-2.0](LICENSE). The separate frontend repository is also licensed under Apache-2.0.

## Design decisions and trust model

- The contract, not the web server, validates issuer, technician and owner authorization.
- Product serial numbers should not be stored in plaintext. The contract stores a 32-byte commitment/hash supplied by the issuer.
- Repair summaries should not contain personal data. Use a content hash for invoices or detailed reports stored off-chain with the owner's consent.
- The contract caps repair history at 50 entries per product to bound storage and retrieval cost. For products requiring more, use paginated event indexing in a future version.
- Issuers and technicians are managed by the administrator in this MVP. Production governance should migrate to a multisig or a governed registry.
- The initial issuer controls warranty extensions; a production design may introduce manufacturer-specific policy contracts.

## Prerequisites

Install Rust, the `wasm32v1-none` target and Stellar CLI. See the official [Soroban documentation](https://developers.stellar.org/docs/build/smart-contracts/getting-started).

```bash
rustup target add wasm32v1-none
cargo install --locked stellar-cli
stellar keys generate reloop-admin --network testnet
stellar keys fund reloop-admin --network testnet
```

## Build and test

```bash
cargo test -p reloop-contract
stellar contract build --package reloop-contract
```

## Deploy to Testnet

```bash
chmod +x scripts/deploy-testnet.sh
./scripts/deploy-testnet.sh
```

This starter pins `soroban-sdk` 30.1.0. The Soroban WASM target is `wasm32v1-none`; use Stellar CLI v30 or newer. The script prints a contract ID. Initialize once with the command printed by the script. Then register issuer and technician addresses using `set_issuer` and `set_technician`.

Do not commit secret keys or `.env` files. Testnet is public and has no real monetary value, but transactions are still public and irreversible.

## Frontend

- Repository: [reloop-frontend](https://github.com/ReLoop-Protocol/reloop-frontend)
- Live Testnet app: [frontend-reloop.vercel.app](https://frontend-reloop.vercel.app/)
- Stack: React, TypeScript, Vite, Stellar JavaScript SDK and Varial wallet SDK
- Local setup and browser wallet requirements are documented in the frontend README.

## Contract interface

- `initialize(admin)`
- `admin()`
- `set_issuer(issuer, enabled)` / `is_issuer(issuer)`
- `set_technician(technician, enabled)` / `is_technician(technician)`
- `register_product(issuer, owner, id, name, category, manufacturer, serial_hash, warranty_expires_at)`
- `get_product(id)`
- `transfer_ownership(id, new_owner)`
- `record_repair(id, technician, summary, parts_hash)`
- `get_repair_history(id)`
- `warranty_status(id)`
- `extend_warranty(id, issuer, new_expiry)`

## Before a production release

1. Run tests with the exact Soroban SDK / Protocol version selected for the target network.
2. Add property-based and authorization-negative tests.
3. Add contract upgrade governance or explicitly make the contract immutable.
4. Review storage TTL extension and archival recovery strategy.
5. Add pagination for repair history and define a data-retention strategy.
6. Generate TypeScript bindings from the deployed contract spec.
7. Review wallet signing, Soroban RPC simulation and Testnet flows across supported browsers.
8. Keep the public issue tracker supplied with scoped contributor tasks and maintain the contribution guide.

## Community

- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Support](SUPPORT.md)
- [Drips Wave submission brief](DRIPS_WAVE_SUBMISSION.md)
- [Suggested Drips Wave issue drafts](DRIPS_WAVE_ISSUES.md)
- ReLoop GitHub organization: [ReLoop-Protocol](https://github.com/ReLoop-Protocol)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Security issues should be reported privately to the maintainers rather than opened as public exploit reports.
