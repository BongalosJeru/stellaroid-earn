#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Env, Address, BytesN};

#[test]
fn test_register_certificate_happy_path() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, StellaroidEarn);
    let client = StellaroidEarnClient::new(&env, &contract_id);

    let student = Address::generate(&env);
    let cert_hash: BytesN<32> = BytesN::from_array(&env, &[1u8; 32]);

    let result = client.register_certificate(&student, &cert_hash);
    assert_eq!(result, true);
}

#[test]
fn test_duplicate_registration_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, StellaroidEarn);
    let client = StellaroidEarnClient::new(&env, &contract_id);

    let student = Address::generate(&env);
    let cert_hash: BytesN<32> = BytesN::from_array(&env, &[2u8; 32]);

    client.register_certificate(&student, &cert_hash);

    let result = std::panic::catch_unwind(|| {
        client.register_certificate(&student, &cert_hash);
    });
    assert!(result.is_err());
}

#[test]
fn test_storage_reflects_correct_owner() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, StellaroidEarn);
    let client = StellaroidEarnClient::new(&env, &contract_id);

    let student = Address::generate(&env);
    let cert_hash: BytesN<32> = BytesN::from_array(&env, &[3u8; 32]);

    client.register_certificate(&student, &cert_hash);

    let owner = client.get_owner(&cert_hash);
    assert_eq!(owner, student);
}