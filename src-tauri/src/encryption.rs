use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::Zeroizing;

const KEY_LEN: usize = 32;
const NONCE_LEN: usize = 12;
const SALT_LEN: usize = 16;

#[derive(Debug, Error)]
pub enum EncryptionError {
    #[error("master password cannot be empty")]
    EmptyMasterPassword,
    #[error("invalid encryption salt")]
    InvalidSalt,
    #[error("invalid encryption nonce")]
    InvalidNonce,
    #[error("unable to derive encryption key")]
    KeyDerivation,
    #[error("unable to encrypt vault contents")]
    Encrypt,
    #[error("unable to decrypt vault contents")]
    Decrypt,
    #[error("decrypted vault contents are not valid UTF-8")]
    Utf8(#[from] std::string::FromUtf8Error),
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EncryptedBlob {
    pub salt: Vec<u8>,
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
}

fn derive_key(
    master_password: &str,
    salt: &[u8],
) -> Result<Zeroizing<[u8; KEY_LEN]>, EncryptionError> {
    if master_password.is_empty() {
        return Err(EncryptionError::EmptyMasterPassword);
    }

    if salt.len() != SALT_LEN {
        return Err(EncryptionError::InvalidSalt);
    }

    let mut key = Zeroizing::new([0_u8; KEY_LEN]);
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::default());

    argon2
        .hash_password_into(master_password.as_bytes(), salt, key.as_mut())
        .map_err(|_| EncryptionError::KeyDerivation)?;

    Ok(key)
}

pub fn encrypt_string(
    plaintext: &str,
    master_password: &str,
) -> Result<EncryptedBlob, EncryptionError> {
    let mut salt = vec![0_u8; SALT_LEN];
    let mut nonce = vec![0_u8; NONCE_LEN];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce);

    let key = derive_key(master_password, &salt)?;
    let cipher =
        Aes256Gcm::new_from_slice(key.as_slice()).map_err(|_| EncryptionError::KeyDerivation)?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext.as_bytes())
        .map_err(|_| EncryptionError::Encrypt)?;

    Ok(EncryptedBlob {
        salt,
        nonce,
        ciphertext,
    })
}

pub fn decrypt_string(
    blob: &EncryptedBlob,
    master_password: &str,
) -> Result<String, EncryptionError> {
    if blob.nonce.len() != NONCE_LEN {
        return Err(EncryptionError::InvalidNonce);
    }

    let key = derive_key(master_password, &blob.salt)?;
    let cipher =
        Aes256Gcm::new_from_slice(key.as_slice()).map_err(|_| EncryptionError::KeyDerivation)?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&blob.nonce), blob.ciphertext.as_ref())
        .map_err(|_| EncryptionError::Decrypt)?;

    Ok(String::from_utf8(plaintext)?)
}

#[cfg(test)]
mod tests {
    use super::{decrypt_string, encrypt_string};

    #[test]
    fn encrypts_and_decrypts_known_plaintext() {
        let blob = encrypt_string("correct horse battery staple", "master-password").unwrap();
        let decrypted = decrypt_string(&blob, "master-password").unwrap();

        assert_eq!(decrypted, "correct horse battery staple");
    }

    #[test]
    fn ciphertext_changes_between_encryptions() {
        let first = encrypt_string("same secret", "master-password").unwrap();
        let second = encrypt_string("same secret", "master-password").unwrap();

        assert_ne!(first.ciphertext, second.ciphertext);
        assert_ne!(first.nonce, second.nonce);
    }

    #[test]
    fn handles_empty_and_unicode_plaintext() {
        let empty = encrypt_string("", "master-password").unwrap();
        assert_eq!(decrypt_string(&empty, "master-password").unwrap(), "");

        let unicode = encrypt_string("pāsswörd-🔐", "master-password").unwrap();
        assert_eq!(
            decrypt_string(&unicode, "master-password").unwrap(),
            "pāsswörd-🔐"
        );
    }

    #[test]
    fn rejects_wrong_master_password() {
        let blob = encrypt_string("secret", "master-password").unwrap();

        assert!(decrypt_string(&blob, "wrong-password").is_err());
    }
}
