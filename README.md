# nilkey-example

A small Stellar contract that a GitHub Actions run upgrades and publishes in the Stellar Registry. This repository stores no key: with [Nilkey](https://github.com/lidxgoesgiri/Nilkey), the run itself signs both calls. All the setup in here is [`release.yml`](.github/workflows/release.yml), which calls the release workflow of Nilkey.

| On testnet | Address |
|---|---|
| The contract, from [`src/lib.rs`](src/lib.rs) | [`CDW5POHW…QG52XNT6V`](https://stellar.expert/explorer/testnet/contract/CDW5POHW7R3B5SWV3RPHAIFR6XGF5FLZEX2H2KZVT52ZCEHQG52XNT6V) |
| Its admin, a release account | [`CAPWSOGL…M2GE2LVJH5`](https://stellar.expert/explorer/testnet/contract/CAPWSOGLHTBWWAL2PNDHZJBJ74TCSELU6T3NXTH243ACWOM2GE2LVJH5) |
| The Stellar Registry, which has the wasm as [`nilkey-example`](https://testnet.rgstry.xyz/wasms/unverified/nilkey-example) | [`CDBL7MNO…SYRPNHY4S`](https://stellar.expert/explorer/testnet/contract/CDBL7MNO7UI5OAAIC67UIWKQ4P3S6RVQSFCQXUHUW6TOFCXSYRPNHY4S) |

## How to release

1. Change the contract, raise the number in `version()`, and merge that into `main`.
2. Start [`release.yml`](../../actions/workflows/release.yml).

[This run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51413483659) released version 4. It [upgraded the contract](https://stellar.expert/explorer/testnet/tx/719ccabe8f6e3486ebb832ad5210b49e950769b29b49114fda362f5a26e66852) and [published the wasm](https://stellar.expert/explorer/testnet/tx/c6b66512e5d7f6a399f1cf2f69f44c3c4a42fb4190e4870650deba5c4a4f35ed) in the Registry.

## How it was installed

The API of Nilkey plans the installation. This request gives the plan of this repository:

```bash
curl -X POST https://nilkey-api.vercel.app/api/v1/setup-plans -H 'content-type: application/json' -d '{
  "repository": "lidxgoesgiri/nilkey-example",
  "workflow_file": "release.yml",
  "ref": { "kind": "branch", "name": "main" },
  "environment": "testnet",
  "cargo_package": "example-contract",
  "target": "CDW5POHW7R3B5SWV3RPHAIFR6XGF5FLZEX2H2KZVT52ZCEHQG52XNT6V",
  "owner": "GAZYBX2DOCKGHIRXAVBEEX5V623IZDGNVPVNNWYG63T6GUH2FI2IPDGT",
  "deployer": "GAGDUF27DCWELP6JCWG47JGVBXPTFQXRBXLBT2AABZSIUIS2RGE5IK4W"
}'
```

Its steps:

1. [Create the release account](https://stellar.expert/explorer/testnet/tx/e429421e3d68f8728455c4fbdcb82be7d0f6ef054198acf4d83906a2d2bd3e27). It obeys its owner, and the [release workflow of Nilkey](https://github.com/lidxgoesgiri/Nilkey/blob/8d8d57decbbff1360b99d200eeecc1281145c2fb/.github/workflows/release.yml) when this repository calls it.
2. [Test the key of the owner](https://stellar.expert/explorer/testnet/tx/61c5f20f011f5c66221b15fc57475c31e74f0f4a4cfa1ce4e8d10a1b28ba3fc1).
3. [Make the release account the admin of the contract](https://stellar.expert/explorer/testnet/tx/120c44d78200724a0a876b2e1d0b22f3fcf888fb52128673dbf439c8fbabe594).
4. Commit [`release.yml`](.github/workflows/release.yml).

Then the owner [allowed the same workflow to publish](https://stellar.expert/explorer/testnet/tx/d2927a99881d20d0283923b54c0d29514b327a129f82afed077a43183ddfe94c) in the Registry, only under this name, and `release.yml` got its two `registry` lines.

This is the second release account of the contract. The first one trusted [a workflow with all the steps](https://github.com/lidxgoesgiri/nilkey-example/blob/e6ea78b/.github/workflows/release.yml) in this repository, and released versions [2](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51300241887) and [3](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51403108942). It was the admin before step 3, so its owner sent that step with the [script of the guide](https://github.com/lidxgoesgiri/Nilkey/blob/main/docs/install.md#later). It also [handed over its name](https://stellar.expert/explorer/testnet/tx/b8e185889640e73ed3ecd2b16375cc63fa40ccb0fd620c7316138e4ea11f35bc) in the Registry.

## Attacks from here

[`attack.yml`](.github/workflows/attack.yml) uses the action of Nilkey for two upgrades. The contracts refuse both:

- Upgrade the [demo contract](https://stellar.expert/explorer/testnet/contract/CCE2UYBYBM55TGEUNFTQIZCUHMM42X6JE7BK3VABCA5JNCONEZ3XILKT) of Nilkey. Its account trusts another repository, so it refused [this run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51300247837) with `RepositoryMismatch` (4010). A fork of this repository gets the same answer.
- Upgrade the contract of this repository with a job of our own, from the right branch and environment. Its account trusts only the release workflow of Nilkey, so it refused [this run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51413489600) with `WorkflowMismatch` (4013).

## Develop

```bash
cargo test --locked
stellar contract build --locked
```

You need Rust and the [Stellar CLI](https://developers.stellar.org/docs/tools/cli). Rust installs the right version by itself, because of `rust-toolchain.toml`.
