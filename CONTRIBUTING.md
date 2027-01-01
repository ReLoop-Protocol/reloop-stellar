# Contributing to ReLoop

Thanks for helping make product histories more portable and trustworthy.

## Start here

1. Read the README and understand the trust model.
2. Check the issues in the [contract repository](https://github.com/ReLoop-Protocol/reloop-stellar/issues) or [frontend repository](https://github.com/ReLoop-Protocol/reloop-frontend/issues), and discuss substantial changes before starting.
3. Keep pull requests focused and include tests for contract behavior.
4. Never commit seed phrases, private keys, `.env` files or real customer data.
5. Follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Development checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
stellar contract build --package reloop-contract
```

## Pull requests

Include: problem statement, approach, test evidence, storage/authorization implications, and screenshots for frontend changes. Contract changes must explain their impact on existing product records and deployed instances.

Use the repository pull request template. Link related issues and call out any Testnet transaction or data migration needed to verify the change.

## Good first contribution areas

- Add negative authorization tests for each privileged entry point.
- Add repair-history pagination and storage TTL tests.
- Add contract event indexer with reorg/duplicate handling.
- Generate typed TypeScript bindings from the deployed contract spec.
- Add accessibility and mobile layout tests to the frontend.
