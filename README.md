# nilkey-example

A small Stellar contract that a GitHub Actions run upgrades and publishes in the Stellar Registry. This repository stores no key: with [Nilkey](https://github.com/lidxgoesgiri/Nilkey), the run itself signs both calls.

| On testnet | Address |
|---|---|
| The contract, from [`src/lib.rs`](src/lib.rs) | [`CDW5POHW…QG52XNT6V`](https://stellar.expert/explorer/testnet/contract/CDW5POHW7R3B5SWV3RPHAIFR6XGF5FLZEX2H2KZVT52ZCEHQG52XNT6V) |
| Its admin, a release account | [`CD2PPOIK…GICKELW36`](https://stellar.expert/explorer/testnet/contract/CD2PPOIK4D46RIOZKDYUDB236AUCKVX7FMHGCQYLLCUQK6XGICKELW36) |
| The Stellar Registry, which has the wasm as [`nilkey-example`](https://testnet.rgstry.xyz/wasms/unverified/nilkey-example) | [`CDBL7MNO…SYRPNHY4S`](https://stellar.expert/explorer/testnet/contract/CDBL7MNO7UI5OAAIC67UIWKQ4P3S6RVQSFCQXUHUW6TOFCXSYRPNHY4S) |

## How to release

1. Change the contract, raise the number in `version()`, and merge that into `main`.
2. Start [`release.yml`](../../actions/workflows/release.yml).

[This run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51300241887) released version 2 in [one transaction](https://stellar.expert/explorer/testnet/tx/0afe466e1269cacaad6572c99a041e3eb76af0d72614a563bfd4c1813c576091).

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

Its commands ran as they are:

1. [Create the release account](https://stellar.expert/explorer/testnet/tx/4a8e77451aaae847596109e67264a1ed4a728bb213fa09d4af9d96a5d908252b), which obeys the workflow of this repository and its owner.
2. [Test the key of the owner](https://stellar.expert/explorer/testnet/tx/db7e5c54fadec9ab8ce05e1b60c83022e27e14da09f5e10c2d1dde19088aba7d).
3. [Make the release account the admin of the contract](https://stellar.expert/explorer/testnet/tx/f921574da28d7387d968cb58f465594df8497b67f481212427b324ee7de44343).
4. Commit [`release.yml`](.github/workflows/release.yml).

Later, the owner [allowed the same workflow to publish](https://stellar.expert/explorer/testnet/tx/a96e1f03f64733010ba99d37e1ea760fd264312450dfc1eda3a5dd1bd28d3a52) in the Registry, only under this name, and `release.yml` got a second step.

## An attack from here

[`attack.yml`](.github/workflows/attack.yml) uses the same action to upgrade the [demo contract](https://stellar.expert/explorer/testnet/contract/CCE2UYBYBM55TGEUNFTQIZCUHMM42X6JE7BK3VABCA5JNCONEZ3XILKT) of Nilkey. The account of that contract trusts another repository, so it refused [this run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51300247837) with `RepositoryMismatch` (4010). A fork of this repository gets the same answer.

## Develop

```bash
cargo test --locked
stellar contract build --locked
```

You need Rust and the [Stellar CLI](https://developers.stellar.org/docs/tools/cli). Rust installs the right version by itself, because of `rust-toolchain.toml`.
