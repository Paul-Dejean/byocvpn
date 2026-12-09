use byocvpn_core::{
    error::Result,
    storage::credentials::{CredentialStore, StoredCredentials},
};
use serde::{Deserialize, Serialize};

const TENANCY_OCID_FIELD: &str = "tenancy_ocid";
const USER_OCID_FIELD: &str = "user_ocid";
const FINGERPRINT_FIELD: &str = "fingerprint";
const PRIVATE_KEY_PEM_FIELD: &str = "private_key_pem";
const REGION_FIELD: &str = "region";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct OracleCredentials {
    pub tenancy_ocid: String,
    pub user_ocid: String,
    pub fingerprint: String,
    pub private_key_pem: String,
    pub region: String,
}

impl StoredCredentials for OracleCredentials {
    const CREDENTIALS_SECTION: &'static str = "ORACLE";

    fn from_store(store: &CredentialStore) -> Result<Self> {
        let pem_escaped = store.require(Self::CREDENTIALS_SECTION, PRIVATE_KEY_PEM_FIELD)?;
        Ok(Self {
            tenancy_ocid: store.require(Self::CREDENTIALS_SECTION, TENANCY_OCID_FIELD)?,
            user_ocid: store.require(Self::CREDENTIALS_SECTION, USER_OCID_FIELD)?,
            fingerprint: store.require(Self::CREDENTIALS_SECTION, FINGERPRINT_FIELD)?,
            private_key_pem: normalize_pem(&pem_escaped.replace("\\n", "\n")),
            region: store.require(Self::CREDENTIALS_SECTION, REGION_FIELD)?,
        })
    }

    fn write_to_store(&self, store: &mut CredentialStore) {
        let cleaned_pem = normalize_pem(&self.private_key_pem);
        let pem_single_line = cleaned_pem.replace('\n', "\\n");
        store.set(
            Self::CREDENTIALS_SECTION,
            TENANCY_OCID_FIELD,
            &self.tenancy_ocid,
        );
        store.set(Self::CREDENTIALS_SECTION, USER_OCID_FIELD, &self.user_ocid);
        store.set(
            Self::CREDENTIALS_SECTION,
            FINGERPRINT_FIELD,
            &self.fingerprint,
        );
        store.set(
            Self::CREDENTIALS_SECTION,
            PRIVATE_KEY_PEM_FIELD,
            &pem_single_line,
        );
        store.set(Self::CREDENTIALS_SECTION, REGION_FIELD, &self.region);
    }
}

fn normalize_pem(raw: &str) -> String {
    let normalised = raw.replace("\r\n", "\n").replace('\r', "\n");

    let Some(begin_pos) = normalised.find("-----BEGIN ") else {
        return normalised.trim().to_string();
    };

    let end_prefix = "-----END ";
    let from_begin = normalised.get(begin_pos..).unwrap_or(&normalised);
    let Some(end_start) = from_begin.rfind(end_prefix) else {
        return from_begin.trim().to_string();
    };

    let end_line_end = from_begin
        .get(end_start..)
        .and_then(|rest| rest.find('\n'))
        .map_or(from_begin.len(), |newline_offset| {
            end_start + newline_offset + 1
        });

    from_begin
        .get(..end_line_end)
        .unwrap_or(from_begin)
        .trim_end()
        .to_string()
}

#[cfg(test)]
mod tests;
