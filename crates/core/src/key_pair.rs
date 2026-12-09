use std::fmt::{Debug, Formatter, Result as FmtResult};

use base64::{Engine, engine::general_purpose};
use boringtun::x25519::{PublicKey, StaticSecret};
use rand::{Rng, rng};

const PRIVATE_KEY_LENGTH: usize = 32;

pub struct KeyPair {
    pub private_key: String,
    pub public_key: String,
}

impl Debug for KeyPair {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter
            .debug_struct("KeyPair")
            .field("public_key", &self.public_key)
            .finish_non_exhaustive()
    }
}

pub fn generate_key_pair() -> KeyPair {
    let mut private_key_bytes = [0_u8; PRIVATE_KEY_LENGTH];
    rng().fill_bytes(&mut private_key_bytes);
    let private_key = StaticSecret::from(private_key_bytes);
    let public_key = PublicKey::from(&private_key);

    KeyPair {
        private_key: general_purpose::STANDARD.encode(private_key.to_bytes()),
        public_key: general_purpose::STANDARD.encode(public_key.as_bytes()),
    }
}
