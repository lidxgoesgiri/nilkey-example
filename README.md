# nilkey-example

A small Stellar contract that shows how a repository uses [Nilkey](https://github.com/lidxgoesgiri/Nilkey): a workflow run upgrades the contract, and the repository has no deploy key.

The contract is in [`src/lib.rs`](src/lib.rs). It tells its version, and only its admin can upgrade it.

```bash
cargo test --locked
stellar contract build --locked
```

You need Rust and the [Stellar CLI](https://developers.stellar.org/docs/tools/cli). Rust installs the right version by itself, because of `rust-toolchain.toml`.
