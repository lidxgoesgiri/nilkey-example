extern crate std;

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{Example, ExampleClient};

/// The smallest contract that the network accepts. It has no functions.
const EMPTY_CONTRACT: &[u8] =
    b"\0asm\x01\0\0\0\0\x1e\x11contractenvmetav0\0\0\0\0\0\0\0\x1c\0\0\0\0";

#[test]
fn obeys_only_its_admin() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let app = ExampleClient::new(&env, &env.register(Example, (&admin,)));
    let other = Address::generate(&env);
    let wasm = env.deployer().upload_contract_wasm(EMPTY_CONTRACT);

    assert!(app.try_set_admin(&other).is_err());
    assert!(app.try_upgrade(&wasm).is_err());
    assert_eq!(app.admin(), admin);

    env.mock_all_auths();
    app.set_admin(&other);
    assert_eq!(app.admin(), other);

    app.upgrade(&wasm);
    assert!(app.try_admin().is_err(), "the old code still answers");
}
