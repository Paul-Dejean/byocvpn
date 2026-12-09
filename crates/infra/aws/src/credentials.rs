use byocvpn_core::{
    error::Result,
    storage::credentials::{CredentialStore, StoredCredentials},
};
use serde::{Deserialize, Serialize};

const ACCESS_KEY_ID_FIELD: &str = "access_key_id";
const SECRET_ACCESS_KEY_FIELD: &str = "secret_access_key";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct AwsCredentials {
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl StoredCredentials for AwsCredentials {
    const CREDENTIALS_SECTION: &'static str = "AWS";

    fn from_store(store: &CredentialStore) -> Result<Self> {
        Ok(Self {
            access_key_id: store.require(Self::CREDENTIALS_SECTION, ACCESS_KEY_ID_FIELD)?,
            secret_access_key: store.require(Self::CREDENTIALS_SECTION, SECRET_ACCESS_KEY_FIELD)?,
        })
    }

    fn write_to_store(&self, store: &mut CredentialStore) {
        store.set(
            Self::CREDENTIALS_SECTION,
            ACCESS_KEY_ID_FIELD,
            &self.access_key_id,
        );
        store.set(
            Self::CREDENTIALS_SECTION,
            SECRET_ACCESS_KEY_FIELD,
            &self.secret_access_key,
        );
    }
}
