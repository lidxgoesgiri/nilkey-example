# nilkey-example

A small Stellar contract that a GitHub Actions run upgrades and publishes in the Stellar Registry. This repository stores no key: with [Nilkey](https://github.com/lidxgoesgiri/Nilkey), the run itself signs both calls. All the setup in here is [`release.yml`](.github/workflows/release.yml), which calls the release workflow of Nilkey.

| On testnet | Address |
|---|---|
| The contract, from [`src/lib.rs`](src/lib.rs) | [`CDW5POHW…QG52XNT6V`](https://stellar.expert/explorer/testnet/contract/CDW5POHW7R3B5SWV3RPHAIFR6XGF5FLZEX2H2KZVT52ZCEHQG52XNT6V) |
| Its admin, a release account | [`CAPWSOGL…M2GE2LVJH5`](https://stellar.expert/explorer/testnet/contract/CAPWSOGLHTBWWAL2PNDHZJBJ74TCSELU6T3NXTH243ACWOM2GE2LVJH5) |
| The same contract a second time, for the [Perch account](#with-a-perch-account) | [`CBEKMIFD…ESS6V3BL`](https://stellar.expert/explorer/testnet/contract/CBEKMIFDFKGW5JZTGYFVWXF4RG3YW5X436TZNQKAP3W2YTBDESS6V3BL) |
| Its admin, the Perch account | [`CB5SSH4L…LHGSC3A5`](https://stellar.expert/explorer/testnet/contract/CB5SSH4LRUSU6DQR6AFRT6IVMSZOWE73JKSIR56XIXHOLFOWLHGSC3A5) |
| The same contract a third time, for releases that [a person approves too](#with-the-approval-of-a-person) | [`CBTG4RV4…Y6SPYTHW`](https://stellar.expert/explorer/testnet/contract/CBTG4RV4AEI4LL37ORQVISY6YIFUYZELWB7YSMVZPXRBWPCZY6SPYTHW) |
| Its admin, a release account | [`CC6YH7T4…XKPDMR4Y7`](https://stellar.expert/explorer/testnet/contract/CC6YH7T4OFJWN43B34OSFT6AQBYSDG5HRMAOKLI33EOUVTKXKPDMR4Y7) |
| The same contract a fourth time, which [a run deployed](#deployed-by-a-run) | [`CA7PDBFE…Q4KECL55Y`](https://stellar.expert/explorer/testnet/contract/CA7PDBFE2A6IYE43SKVHVQDSOVM25MA2RRKMH2ZLMVQL232Q4KECL55Y) |
| Its admin, a release account | [`CBB455OH…RTMGA2USNR`](https://stellar.expert/explorer/testnet/contract/CBB455OHC2FHYSDDHW67YSD2UE7XTKXY6AHFHRUX53OACWRTMGA2USNR) |
| The Stellar Registry, which has the wasm as [`nilkey-example`](https://testnet.rgstry.xyz/wasms/unverified/nilkey-example) | [`CDBL7MNO…SYRPNHY4S`](https://stellar.expert/explorer/testnet/contract/CDBL7MNO7UI5OAAIC67UIWKQ4P3S6RVQSFCQXUHUW6TOFCXSYRPNHY4S) |

## How to release

1. Change the contract, raise the number in `version()`, and merge that into `main`.
2. Start [`release.yml`](../../actions/workflows/release.yml).

[This run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51423327273) released version 5. It [upgraded the contract](https://stellar.expert/explorer/testnet/tx/e8e07389e3452500146a18330f44196eb41d1918d9deb164d841df15809cc1bd) and [published the wasm](https://stellar.expert/explorer/testnet/tx/abe3288618abc0b7c331238357295653fd9bf9475974e7f828bd7ea226161013) in the Registry. Another machine [built the same commit again](https://github.com/lidxgoesgiri/Nilkey/blob/main/evidence/README.md#a-second-build) and got the same wasm. You can [do that too](https://github.com/lidxgoesgiri/Nilkey/blob/main/docs/security.md#what-a-release-proves).

## With a Perch account

[Perch](https://github.com/stellar-registry/perch) is a smart account from the Stellar Registry project. The contract runs a second time, with a Perch account as its admin and no release account. The owner of that account let the release workflow in with [one grant](https://stellar.expert/explorer/testnet/tx/bd2d0e9169ef937febced5ec7d5e9d520ba9a7527906747f59fd228b63d3c85c). The workflow may call `upgrade` of this contract and publish as `nilkey-example-perch`, and nothing else.

[`release-perch.yml`](.github/workflows/release-perch.yml) makes the release. [This run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51432189937) [upgraded the contract](https://stellar.expert/explorer/testnet/tx/442ad2a33d646012af28c507d7f34501c99df7c7ee2e244067505c6d371d5183) to version 6 and [published the wasm](https://stellar.expert/explorer/testnet/tx/01ff19b6adf575f89b717f9bc5b361021b2db0cb69269a8b88064efbc326a387). [The guide](https://github.com/lidxgoesgiri/Nilkey/blob/main/docs/install.md#use-a-perch-account) has the steps.

## With the approval of a person

The contract runs a third time, with a release account whose rule names a person besides the workflow. GitHub alone cannot release it: the person signs too, for one wasm. We hold both ends here, because this is a test. The key of the person exists only for it, on our computer and not in GitHub.

[`release-approved.yml`](.github/workflows/release-approved.yml) has one field, for that approval. We started it twice at the same commit:

1. Without an approval, the contract refused [this run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51867253404) with `SignersMissing` (4105).
2. Another run [built the commit again](https://github.com/lidxgoesgiri/Nilkey/actions/runs/51867488192) and got the same wasm, so the person approved it. With the approval in the field, [this run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/51867670979) [upgraded the contract](https://stellar.expert/explorer/testnet/tx/4e98c65d50663c34bc4af7138245d3023b455626baa9fa68a51d9fd6f39b76fb) to version 7. The transaction has both signatures.

[The guide](https://github.com/lidxgoesgiri/Nilkey/blob/main/docs/install.md#let-a-person-approve-each-release) has the steps.

## Deployed by a run

No key was ever the admin of the fourth contract. We [created its release account](https://stellar.expert/explorer/testnet/tx/d26bde9dd844b14ad547ff2e9445b6ce7cc6f07dd14066f0b1362dffe840781e) first, with rules that name the address the contract would get. Then [this run](https://github.com/lidxgoesgiri/nilkey-example/actions/runs/52056835204) built version 8 and [published the wasm](https://stellar.expert/explorer/testnet/tx/da4b07b1b6e6d347abd87fbea7ddd5a7e319c40571da949269e4e88d40cd8665) in the Stellar Registry as [`nilkey-example-first`](https://testnet.rgstry.xyz/wasms/unverified/nilkey-example-first). The Registry [deployed the contract](https://stellar.expert/explorer/testnet/tx/c17233fc4189fc96845eebfff4b6083c85f274f8660ea6761490fcfe735ad7ec) from it, with the release account as the admin.

[`release-first.yml`](.github/workflows/release-first.yml) had one more line for that run, `first-version: true`. We deleted it with the next version, so a run upgrades the contract now. [The guide](https://github.com/lidxgoesgiri/Nilkey/blob/main/docs/install.md#deploy-the-first-version) has the steps.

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

Then the owner [allowed the same workflow to publish](https://stellar.expert/explorer/testnet/tx/d2927a99881d20d0283923b54c0d29514b327a129f82afed077a43183ddfe94c) in the Registry, only under this name, and `release.yml` got its two `registry` lines. Since then, the owner has [moved both rules](https://github.com/lidxgoesgiri/Nilkey/blob/main/evidence/README.md#a-newer-shared-workflow) to newer commits of the release workflow.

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
