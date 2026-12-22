use crate::{GoErr, Result};
use smpl_jwt::RSAKey;
use std::fs::File;
use std::io::prelude::*;

use std::str::FromStr;

#[derive(Serialize, Deserialize, Clone)]
pub struct Credentials {
    #[serde(rename = "type")]
    t: String,
    project_id: String,
    private_key_id: String,
    private_key: String,
    client_email: String,
    client_id: String,
    auth_uri: String,
    // pub(crate) to this can be overriden in tests
    pub(crate) token_uri: String,
    auth_provider_x509_cert_url: String,
    client_x509_cert_url: String,
}

/// Redacts the private key so that logging credentials does not disclose it.
impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credentials")
            .field("t", &self.t)
            .field("project_id", &self.project_id)
            .field("private_key_id", &self.private_key_id)
            .field("private_key", &"[REDACTED]")
            .field("client_email", &self.client_email)
            .field("client_id", &self.client_id)
            .field("auth_uri", &self.auth_uri)
            .field("token_uri", &self.token_uri)
            .field(
                "auth_provider_x509_cert_url",
                &self.auth_provider_x509_cert_url,
            )
            .field("client_x509_cert_url", &self.client_x509_cert_url)
            .finish()
    }
}

impl Credentials {
    #[allow(clippy::result_large_err)]
    pub fn from_file(fp: &str) -> Result<Self> {
        let mut f = File::open(fp)?;
        let mut buffer = Vec::new();
        f.read_to_end(&mut buffer)?;
        Ok(serde_json::from_slice(buffer.as_slice())?)
    }

    #[allow(clippy::result_large_err)]
    pub fn rsa_key(&self) -> Result<RSAKey> {
        Ok(RSAKey::from_str(&self.private_key)?)
    }

    pub fn iss(&self) -> String {
        self.client_email.clone()
    }

    pub fn project(&self) -> String {
        self.project_id.clone()
    }

    pub fn token_uri(&self) -> String {
        self.token_uri.clone()
    }
}

impl FromStr for Credentials {
    type Err = GoErr;
    fn from_str(s: &str) -> Result<Self, GoErr> {
        Ok(serde_json::from_str(s)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_redacts_private_key() {
        let mut credentials =
            Credentials::from_file("dummy_credentials_file_for_tests.json").unwrap();
        credentials.private_key = "private-key-sentinel".to_string();

        for output in [format!("{credentials:?}"), format!("{credentials:#?}")] {
            assert!(!output.contains("private-key-sentinel"));
            assert!(output.contains("[REDACTED]"));
            assert!(output.contains(&credentials.client_email));
        }
    }
}
