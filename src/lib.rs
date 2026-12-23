//! A contract that tells its version, and that its admin can upgrade.
#![no_std]

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, ContractExecutable, Env};

#[contracttype]
enum DataKey {
    Admin,
}

#[contract]
pub struct Example;

#[contractimpl]
impl Example {
    pub fn __constructor(e: &Env, admin: Address) {
        e.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Goes up with each release.
    pub fn version() -> u32 {
        2
    }

    pub fn admin(e: &Env) -> Address {
        e.storage().instance().get(&DataKey::Admin).unwrap()
    }

    pub fn set_admin(e: &Env, new_admin: Address) {
        Self::admin(e).require_auth();
        e.storage().instance().set(&DataKey::Admin, &new_admin);
    }

    pub fn upgrade(e: &Env, new_wasm_hash: BytesN<32>) {
        Self::admin(e).require_auth();
        e.deployer()
            .update_current_contract(ContractExecutable::Wasm(new_wasm_hash));
    }
}
