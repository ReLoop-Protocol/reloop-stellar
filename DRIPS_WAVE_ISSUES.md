# Suggested Drips Wave issues

This backlog contains 15 draft issues for each repository. Labels below are the GitHub labels to apply. Suggested complexity uses the Wave values: Trivial (100 points), Medium (150 points), and High (200 points). Confirm repository and organization budget after approval, and publish only the subset that fits the active Wave.

## Contract repository: `reloop-stellar`

### 1. Add negative authorization tests for role registry changes

Labels: `bug`, `enhancement`, `good first issue`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Tests prove non-admin accounts cannot enable or disable issuers or technicians.
- Each failed call leaves the corresponding registry value unchanged.
- Use explicit Soroban authorization assertions.
- `cargo test -p reloop-contract` passes.

### 2. Test warranty-extension storage TTL renewal

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- A test advances the ledger until the product entry is near the renewal threshold, extends the warranty, and verifies the product entry TTL is renewed as expected.
- The test explains the expected product and instance TTL behavior.
- `cargo test -p reloop-contract` passes.

### 3. Document contract events for indexer consumers

Labels: `documentation`, `enhancement`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Documentation lists every emitted event, topics, payload fields, and represented state change.
- Include examples for product registration, transfer, repair, warranty extension, and role updates.
- Explain that consumers should re-read contract state when they need authoritative current values.
- Event descriptions match `contracts/reloop/src/lib.rs`.

### 4. Add a repair-history limit boundary test

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Tests record repairs up to the configured maximum and verify the next append fails with the expected error.
- The failed append does not change the repair count or existing history.
- `cargo test -p reloop-contract` passes.

### 5. Test failed product registration leaves no partial state

Labels: `bug`, `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Cover an unregistered issuer and an invalid warranty expiry.
- Each failed registration leaves product lookup and repair history in the expected not-registered state.
- `cargo test -p reloop-contract` passes.

### 6. Add contract input-boundary validation

Labels: `enhancement`  
Suggested Wave complexity: High (200 points)

Acceptance criteria

- Define documented maximum lengths for product ID, name, category, manufacturer, and repair summary.
- Reject empty or over-limit values consistently in contract entry points.
- Add boundary tests for accepted maximum and rejected over-maximum values.
- `cargo test -p reloop-contract` passes and README lists the limits.

### 7. Add issuer and technician registry lifecycle tests

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Test enabling, disabling, and re-enabling both issuer and technician roles.
- Verify registry reads match each update and unauthorized callers cannot change them.
- `cargo test -p reloop-contract` passes.

### 8. Test warranty-status expiry boundary behavior

Labels: `bug`, `enhancement`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Tests cover timestamps immediately before, equal to, and after the stored expiry.
- Document whether expiry is inclusive and ensure tests match that rule.
- `cargo test -p reloop-contract` passes.

### 9. Add a property test for monotonic warranty extensions

Labels: `enhancement`  
Suggested Wave complexity: High (200 points)

Acceptance criteria

- Property or table-driven tests show successful extensions strictly increase expiry.
- Equal and shorter expiries fail without changing stored warranty state.
- `cargo test -p reloop-contract` passes.

### 10. Specify repair-history retention and archival behavior

Labels: `documentation`, `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Document the 50-record cap, persistent storage TTL renewal, and behavior if entries expire or require archival recovery.
- Identify which guarantees are provided by contract state and which require event indexing.
- README links to the policy.

### 11. Add repair-history pagination design and interface proposal

Labels: `enhancement`, `documentation`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Propose a stable cursor or offset strategy compatible with Soroban limits.
- Explain compatibility with existing `get_repair_history` callers and the current cap.
- Include an implementation plan and tests needed before changing the public contract interface.

### 12. Generate and publish TypeScript contract bindings

Labels: `enhancement`, `documentation`  
Suggested Wave complexity: High (200 points)

Acceptance criteria

- Add a reproducible command that generates bindings from the built contract specification.
- Commit generated types or document where the versioned package is published.
- Verify generated method and data types against the contract spec.

### 13. Add an event schema and versioning note

Labels: `documentation`, `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Document current event names, topics, payloads, and compatibility expectations.
- Describe how future payload changes should be introduced without silently breaking consumers.
- Link the schema note from README.

### 14. Add a Testnet deployment verification checklist

Labels: `documentation`, `good first issue`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Checklist covers build artifact, network, contract ID, initialization, role setup, and explorer verification.
- Include safe handling guidance for deployer and admin keys.
- Link the checklist from README and deployment script docs.

### 15. Document contract upgrade and governance options

Labels: `documentation`, `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Explain current upgradeability or immutability guarantees based on the deployment process.
- Compare practical admin multisig, governed registry, and immutable deployment options.
- State which choices require a new contract deployment or migration.

## Frontend repository: `reloop-frontend`

### 1. Add accessible labels and wallet status announcements

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Every input has a programmatic label and action controls have clear accessible names.
- Wallet connection and transaction progress, success, and error states are announced through live regions.
- Keyboard-only operation is documented for lookup, connection, and transaction review.
- `npm run build` passes.

### 2. Add responsive layout checks for passport and transaction panels

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Record or automate checks at 320px, 375px, 768px, and desktop widths.
- Long Stellar addresses, product names, and status messages do not cause horizontal page overflow.
- Include reproducible steps or screenshots.

### 3. Show product and network context in transaction review

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Every transaction review displays operation, product ID, Stellar Testnet, and relevant destination or value.
- The UI reports completion only after successful confirmation.
- Cancelled signing returns to the app with a clear status.
- `npm run build` passes.

### 4. Improve product lookup error and empty states

Labels: `bug`, `enhancement`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Distinguish invalid ID input, missing product, RPC/network failure, and empty repair history.
- Each state gives a useful next action without exposing raw SDK stack traces.
- `npm run build` passes.

### 5. Add an indexer-backed product discovery interface proposal

Labels: `enhancement`, `documentation`  
Suggested Wave complexity: High (200 points)

Acceptance criteria

- Document an event-indexing approach for listing and searching registered products by public fields.
- Cover event replay, duplicate delivery, pagination, and reorg or ledger rollback handling.
- Clearly identify the contract as authoritative and the index as a discovery layer.

### 6. Improve wallet disconnect and account-change handling

Labels: `bug`, `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Detect disconnect and account changes from the wallet provider where supported.
- Clear or refresh role-specific UI when the connected account changes.
- Show a clear reconnect state and prevent stale-account transaction submission.
- `npm run build` passes.

### 7. Add focused unit tests for product parsing and formatting

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Extract or expose pure parsing/formatting helpers for product, warranty, address, and timestamp data.
- Add tests for normal values, malformed RPC values, and boundary timestamps.
- Add a documented test command and ensure it passes.

### 8. Add a browser smoke-check guide for the deployed Testnet app

Labels: `documentation`, `good first issue`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Guide covers production preview, wallet connection, product lookup, authorized review flows, and safe cancellation before signing.
- Include console and network checks plus the expected Testnet confirmation behavior.
- Link from README.

### 9. Add clipboard actions for product IDs and Stellar addresses

Labels: `enhancement`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Add copy controls to relevant values with accessible labels.
- Announce successful copy and clipboard failure with a visible status.
- `npm run build` passes.

### 10. Add clearer privacy guidance beside public on-chain fields

Labels: `documentation`, `enhancement`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Explain that product details, addresses, repair summaries, and hashes are publicly observable.
- Warn that hashes of predictable inputs can be guessed.
- Ensure guidance appears before submission for registration and repair forms.

### 11. Verify transaction confirmation and refresh behavior

Labels: `bug`, `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Cover pending, confirmed, failed, and confirmed-but-refresh-failed states.
- Prevent duplicate submission while a transaction is pending.
- Confirm a retry path does not imply the prior transaction failed if it was already confirmed.
- Add reproducible verification steps or automated tests.

### 12. Add a reusable transaction status component

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Registration, transfer, repair, and warranty flows use consistent status presentation.
- Status component supports pending, success, failure, and refresh-warning states with accessible announcements.
- `npm run build` and `npm run lint` pass or existing lint warnings are documented.

### 13. Improve product passport print and share presentation

Labels: `enhancement`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Add a print-friendly view containing public product, warranty, and repair data with explorer links.
- Hide wallet controls and decorative elements in print output.
- Verify at desktop and narrow print widths.

### 14. Add frontend environment and deployment configuration documentation

Labels: `documentation`, `enhancement`  
Suggested Wave complexity: Trivial (100 points)

Acceptance criteria

- Document contract ID, network, and RPC configuration sources and how a Testnet deployment is verified.
- Explain which settings are safe to expose in a public client and prohibit secrets in Vite variables.
- Link the guide from README.

### 15. Add a manual accessibility and browser compatibility checklist

Labels: `enhancement`, `documentation`  
Suggested Wave complexity: Medium (150 points)

Acceptance criteria

- Checklist covers keyboard navigation, visible focus, screen-reader status announcements, and supported wallet/browser combinations.
- Include expected behavior for wallet unavailable, rejection, and network mismatch.
- Link the checklist from README and update it when support changes.

## Budget guidance

Do not add all 30 issues to one Wave automatically. Start with a balanced subset, prioritizing the scoped authorization, event-documentation, accessibility, and transaction-context tasks. Trivial, Medium, and High currently represent 100, 150, and 200 base points respectively; confirm each repository's and the organization's remaining budget in Drips after approval.
