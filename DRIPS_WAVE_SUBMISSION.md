# ReLoop | Stellar Drips Wave brief

## Project summary

ReLoop is an open-source product passport built on Stellar Soroban. Its Rust contract maintains product registration, current ownership, warranty state, and authorized repair history. The standalone React and TypeScript frontend reads the deployed Testnet contract and lets authorized Varial wallets register products, transfer ownership, record repairs, and extend warranties.

## Repositories and live demo

- Contract: https://github.com/ReLoop-Protocol/reloop-stellar
- Frontend: https://github.com/ReLoop-Protocol/reloop-frontend
- Deployed Testnet app: https://frontend-reloop.vercel.app/
- Contract: CBAJKUFINXCFRMAOLGA73SU3RTJCVEWLLWS4YYYXGMSM2NKCIVAIVZWA
- Explorer: https://stellar.expert/explorer/testnet/contract/CBAJKUFINXCFRMAOLGA73SU3RTJCVEWLLWS4YYYXGMSM2NKCIVAIVZWA

## Current state

- Soroban contract deployed on Stellar Testnet with issuer and technician registries, product and repair storage, warranty rules, authorization checks, and contract events.
- Contract test suite and CI cover core state changes, authorization, and storage TTL behavior.
- Frontend build and wallet flows support the four contract write operations. The frontend has been deployed to Vercel.
- A production smoke check should be repeated after each deployment. No Mainnet deployment is claimed.

## Why this fits a Wave

The repositories have 30 scoped draft issues between them, covering contract safety and reliability, developer and indexer documentation, frontend usability, wallet behavior, and deployment guidance. Each draft includes completion criteria and an appropriate existing GitHub label. Work is split at repository boundaries so contract changes can be reviewed separately from browser behavior. The backlog is a pool for prioritization; we will select a smaller subset for each Wave according to contributor interest and the approved repository and organization budgets.

## Planned issues

The draft backlog has 15 issues for each repository. Contract issues cover negative authorization and role-registry tests, warranty and repair-history boundary tests, storage TTL behavior, contract input limits, event schema and indexer documentation, repair-history retention and pagination, generated TypeScript bindings, deployment verification, and governance documentation. Frontend issues cover accessible labels and status announcements, responsive layout, transaction review and confirmation states, product lookup errors and discovery, wallet account changes, parsing tests, smoke-check and deployment guidance, clipboard actions, privacy guidance, and print/share presentation. Every draft has observable acceptance criteria and identifies the relevant Rust checks, frontend build or lint commands, or documentation output. Suggested complexities use the Wave's Trivial (100), Medium (150), and High (200) point levels. We will prioritize a smaller set after repository approval and confirm it fits the active per-repository and organization budgets.

## Repository relationship

The repositories are two parts of the same ReLoop product passport system. `reloop-stellar` contains the Rust Soroban contract that authoritatively stores product ownership, warranty state, and repair history and enforces issuer, technician, and owner authorization. `reloop-frontend` is the standalone React and TypeScript web app that reads and writes that contract on Stellar Testnet through the user's wallet. The frontend depends on the contract interface and deployed Testnet contract address; contract changes may require corresponding frontend updates, while browser presentation and accessibility work can be delivered independently. Keeping them separate lets contributors work on the on-chain protocol or the user interface in focused pull requests.

## Public data and trust model

The contract is authoritative for ownership, authorization, repair history, and warranty state. Product names, categories, manufacturer names, repair summaries, addresses, and warranty timestamps are public on-chain. Serial and parts references are represented by SHA-256 hashes, which can be guessed when their inputs are short or predictable. The app warns users not to submit confidential values.

## Security and network scope

The current deployment targets Stellar Testnet and is unaudited. It is for development and demonstration. Do not use it to secure real assets or treat it as a Mainnet-ready service. See [SECURITY.md](SECURITY.md).

## Wave application status

This brief supports the repository application. It does not claim that the repositories have been accepted into a Wave Program. Apply through the Drips Wave app and wait for organizer review.
