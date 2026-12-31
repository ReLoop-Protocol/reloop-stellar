# Contributing to ReLoop

Thanks for helping make product histories more portable and trustworthy.

## Start here

1. Read the README and understand the trust model.
2. Check open issues and claim one before starting substantial work.
3. Keep pull requests focused and include tests for contract behavior.
4. Never commit seed phrases, private keys, `.env` files or real customer data.

## Development checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
stellar contract build --package reloop-contract
```

## Pull requests

Include: problem statement, approach, test evidence, storage/authorization implications, and screenshots for frontend changes. Contract changes must explain their impact on existing product records and deployed instances.

## Good first contribution areas

- Add negative authorization tests for each privileged entry point.
- Add repair-history pagination and storage TTL tests.
- Add contract event indexer with reorg/duplicate handling.
- Generate typed TypeScript bindings from the deployed contract spec.
- Add accessibility and mobile layout tests to the frontend.
