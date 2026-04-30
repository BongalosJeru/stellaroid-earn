#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Env, String, Address, BytesN,
};

#[contracttype]
pub enum DataKey {
    Certificate(BytesN<32>),
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct CertificateRecord {
    pub owner: Address,
    pub hash: BytesN<32>,
    pub verified: bool,
}

#[contract]
pub struct StellaroidEarn;

#[contractimpl]
impl StellaroidEarn {
    pub fn register_certificate(
        env: Env,
        owner: Address,
        cert_hash: BytesN<32>,
    ) -> bool {
        owner.require_auth();

        let key = DataKey::Certificate(cert_hash.clone());

        if env.storage().persistent().has(&key) {
            panic!("Certificate already registered");
        }

        let record = CertificateRecord {
            owner: owner.clone(),
            hash: cert_hash,
            verified: true,
        };
        env.storage().persistent().set(&key, &record);

        env.events().publish(
            (symbol_short!("CERT"), symbol_short!("REG")),
            owner,
        );

        true
    }

    pub fn verify_certificate(
        env: Env,
        cert_hash: BytesN<32>,
    ) -> bool {
        let key = DataKey::Certificate(cert_hash);

        if !env.storage().persistent().has(&key) {
            return false;
        }

        let record: CertificateRecord =
            env.storage().persistent().get(&key).unwrap();

        env.events().publish(
            (symbol_short!("CERT"), symbol_short!("VER")),
            record.owner.clone(),
        );

        record.verified
    }

    pub fn get_owner(
        env: Env,
        cert_hash: BytesN<32>,
    ) -> Address {
        let key = DataKey::Certificate(cert_hash);
        let record: CertificateRecord =
            env.storage().persistent().get(&key)
            .expect("Certificate not found");
        record.owner
    }
}