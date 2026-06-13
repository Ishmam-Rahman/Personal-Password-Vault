use std::path::Path;
use std::time::{Duration, Instant};

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use zeroize::Zeroizing;

use crate::encryption::{self, EncryptedBlob};
use crate::storage;

pub const AUTH_FILE_NAME: &str = "auth.json";
pub const RECOVERY_FILE_NAME: &str = "recovery.json";
pub const MAX_FAILED_LOGIN_ATTEMPTS: u32 = 5;
pub const LOGIN_LOCKOUT_SECONDS: u64 = 30;

#[derive(Debug, Default)]
pub struct LoginRateLimiter {
    failed_attempts: u32,
    locked_until: Option<Instant>,
}

impl LoginRateLimiter {
    pub fn check_login_allowed(&mut self) -> Result<(), Duration> {
        let now = Instant::now();

        if let Some(locked_until) = self.locked_until {
            if locked_until > now {
                return Err(locked_until.duration_since(now));
            }

            self.failed_attempts = 0;
            self.locked_until = None;
        }

        Ok(())
    }

    pub fn record_failed_attempt(&mut self) {
        self.failed_attempts += 1;

        if self.failed_attempts >= MAX_FAILED_LOGIN_ATTEMPTS {
            self.locked_until = Some(Instant::now() + Duration::from_secs(LOGIN_LOCKOUT_SECONDS));
        }
    }

    pub fn record_successful_attempt(&mut self) {
        self.failed_attempts = 0;
        self.locked_until = None;
    }
}

#[derive(Debug, Error)]
pub enum AuthenticationError {
    #[error("email must be a valid address")]
    InvalidEmail,
    #[error("master password must be at least 8 characters")]
    WeakMasterPassword,
    #[error("a vault is already registered on this device")]
    AlreadyRegistered,
    #[error("no vault is registered on this device")]
    NotRegistered,
    #[error("invalid email or master password")]
    InvalidCredentials,
    #[error("invalid email or recovery code")]
    InvalidRecoveryCode,
    #[error("unable to hash master password")]
    HashPassword,
    #[error("unable to parse stored password hash")]
    ParseHash,
    #[error("unable to serialize authentication record: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("recovery encryption failed: {0}")]
    Encryption(#[from] encryption::EncryptionError),
    #[error("authentication storage failed: {0}")]
    Storage(#[from] storage::StorageError),
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AuthRecord {
    pub email: String,
    pub password_hash: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RecoveryRecord {
    pub email: String,
    pub encrypted_master_password: EncryptedBlob,
}

pub fn validate_credentials(email: &str, master_password: &str) -> Result<(), AuthenticationError> {
    let normalized_email = email.trim();

    if normalized_email.is_empty()
        || !normalized_email.contains('@')
        || !normalized_email.contains('.')
    {
        return Err(AuthenticationError::InvalidEmail);
    }

    if master_password.len() < 8 {
        return Err(AuthenticationError::WeakMasterPassword);
    }

    Ok(())
}

fn normalized_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn normalized_recovery_code(recovery_code: &str) -> String {
    recovery_code.trim().to_uppercase()
}

fn generate_recovery_code() -> String {
    let mut bytes = [0_u8; 24];
    OsRng.fill_bytes(&mut bytes);

    bytes
        .chunks(4)
        .map(|chunk| {
            chunk
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("-")
}

fn hash_master_password(master_password: &str) -> Result<String, AuthenticationError> {
    let salt = SaltString::generate(&mut OsRng);

    Ok(Argon2::default()
        .hash_password(master_password.as_bytes(), &salt)
        .map_err(|_| AuthenticationError::HashPassword)?
        .to_string())
}

fn write_auth_record(
    auth_path: &Path,
    email: &str,
    master_password: &str,
) -> Result<AuthRecord, AuthenticationError> {
    let record = AuthRecord {
        email: normalized_email(email),
        password_hash: hash_master_password(master_password)?,
    };
    let serialized = serde_json::to_vec_pretty(&record)?;

    storage::write_secure_file(auth_path, &serialized)?;

    Ok(record)
}

pub fn create_recovery_record(
    recovery_path: &Path,
    email: &str,
    master_password: &str,
) -> Result<String, AuthenticationError> {
    let recovery_code = generate_recovery_code();
    let encrypted_master_password =
        encryption::encrypt_string(master_password, &normalized_recovery_code(&recovery_code))?;
    let record = RecoveryRecord {
        email: normalized_email(email),
        encrypted_master_password,
    };
    let serialized = serde_json::to_vec_pretty(&record)?;

    storage::write_secure_file(recovery_path, &serialized)?;

    Ok(recovery_code)
}

pub fn register_user(
    auth_path: &Path,
    email: &str,
    master_password: &str,
) -> Result<AuthRecord, AuthenticationError> {
    validate_credentials(email, master_password)?;

    if storage::file_exists(auth_path) {
        return Err(AuthenticationError::AlreadyRegistered);
    }

    write_auth_record(auth_path, email, master_password)
}

pub fn login_user(
    auth_path: &Path,
    email: &str,
    master_password: &str,
) -> Result<(), AuthenticationError> {
    if !storage::file_exists(auth_path) {
        return Err(AuthenticationError::NotRegistered);
    }

    let contents = storage::read_file(auth_path)?;
    let record: AuthRecord = serde_json::from_slice(&contents)?;

    if record.email != normalized_email(email) {
        return Err(AuthenticationError::InvalidCredentials);
    }

    let parsed_hash =
        PasswordHash::new(&record.password_hash).map_err(|_| AuthenticationError::ParseHash)?;
    Argon2::default()
        .verify_password(master_password.as_bytes(), &parsed_hash)
        .map_err(|_| AuthenticationError::InvalidCredentials)?;

    Ok(())
}

pub fn recover_master_password(
    recovery_path: &Path,
    email: &str,
    recovery_code: &str,
) -> Result<Zeroizing<String>, AuthenticationError> {
    if !storage::file_exists(recovery_path) {
        return Err(AuthenticationError::NotRegistered);
    }

    let contents = storage::read_file(recovery_path)?;
    let record: RecoveryRecord = serde_json::from_slice(&contents)?;

    if record.email != normalized_email(email) {
        return Err(AuthenticationError::InvalidRecoveryCode);
    }

    let master_password = encryption::decrypt_string(
        &record.encrypted_master_password,
        &normalized_recovery_code(recovery_code),
    )
    .map_err(|_| AuthenticationError::InvalidRecoveryCode)?;

    Ok(Zeroizing::new(master_password))
}

pub fn replace_master_password(
    auth_path: &Path,
    recovery_path: &Path,
    email: &str,
    new_master_password: &str,
) -> Result<String, AuthenticationError> {
    validate_credentials(email, new_master_password)?;
    write_auth_record(auth_path, email, new_master_password)?;
    create_recovery_record(recovery_path, email, new_master_password)
}

pub fn replace_email(
    auth_path: &Path,
    recovery_path: &Path,
    current_email: &str,
    new_email: &str,
    master_password: &str,
) -> Result<String, AuthenticationError> {
    validate_credentials(new_email, master_password)?;
    login_user(auth_path, current_email, master_password)?;
    write_auth_record(auth_path, new_email, master_password)?;
    create_recovery_record(recovery_path, new_email, master_password)
}

#[cfg(test)]
mod tests {
    use super::{
        create_recovery_record, login_user, recover_master_password, register_user, replace_email,
        replace_master_password, AuthenticationError, LoginRateLimiter, MAX_FAILED_LOGIN_ATTEMPTS,
    };

    #[test]
    fn registers_and_logs_in_user() {
        let directory = tempfile::tempdir().unwrap();
        let auth_path = directory.path().join("auth.json");

        register_user(&auth_path, "USER@example.com", "master-password").unwrap();

        assert!(login_user(&auth_path, "user@example.com", "master-password").is_ok());
    }

    #[test]
    fn rejects_invalid_registration_data() {
        let directory = tempfile::tempdir().unwrap();
        let auth_path = directory.path().join("auth.json");

        assert!(matches!(
            register_user(&auth_path, "invalid", "master-password"),
            Err(AuthenticationError::InvalidEmail)
        ));
        assert!(matches!(
            register_user(&auth_path, "user@example.com", "short"),
            Err(AuthenticationError::WeakMasterPassword)
        ));
    }

    #[test]
    fn rejects_invalid_login_credentials() {
        let directory = tempfile::tempdir().unwrap();
        let auth_path = directory.path().join("auth.json");

        register_user(&auth_path, "user@example.com", "master-password").unwrap();

        assert!(matches!(
            login_user(&auth_path, "user@example.com", "wrong-password"),
            Err(AuthenticationError::InvalidCredentials)
        ));
    }

    #[test]
    fn locks_login_after_repeated_failed_attempts() {
        let mut limiter = LoginRateLimiter::default();

        for _ in 0..MAX_FAILED_LOGIN_ATTEMPTS {
            assert!(limiter.check_login_allowed().is_ok());
            limiter.record_failed_attempt();
        }

        assert!(limiter.check_login_allowed().is_err());
    }

    #[test]
    fn clears_failed_attempts_after_successful_login() {
        let mut limiter = LoginRateLimiter::default();

        limiter.record_failed_attempt();
        limiter.record_successful_attempt();

        assert!(limiter.check_login_allowed().is_ok());
    }

    #[test]
    fn creates_recovery_code_for_master_password_recovery() {
        let directory = tempfile::tempdir().unwrap();
        let recovery_path = directory.path().join("recovery.json");

        let recovery_code =
            create_recovery_record(&recovery_path, "USER@example.com", "master-password").unwrap();
        let recovered =
            recover_master_password(&recovery_path, "user@example.com", &recovery_code).unwrap();

        assert_eq!(recovered.as_str(), "master-password");
        assert!(!std::fs::read_to_string(recovery_path)
            .unwrap()
            .contains("master-password"));
    }

    #[test]
    fn rejects_wrong_recovery_code() {
        let directory = tempfile::tempdir().unwrap();
        let recovery_path = directory.path().join("recovery.json");

        create_recovery_record(&recovery_path, "user@example.com", "master-password").unwrap();

        assert!(matches!(
            recover_master_password(&recovery_path, "user@example.com", "wrong-code"),
            Err(AuthenticationError::InvalidRecoveryCode)
        ));
    }

    #[test]
    fn replaces_master_password_and_rotates_recovery_code() {
        let directory = tempfile::tempdir().unwrap();
        let auth_path = directory.path().join("auth.json");
        let recovery_path = directory.path().join("recovery.json");

        register_user(&auth_path, "user@example.com", "old-password").unwrap();
        create_recovery_record(&recovery_path, "user@example.com", "old-password").unwrap();
        let new_recovery_code = replace_master_password(
            &auth_path,
            &recovery_path,
            "user@example.com",
            "new-password",
        )
        .unwrap();

        assert!(login_user(&auth_path, "user@example.com", "old-password").is_err());
        assert!(login_user(&auth_path, "user@example.com", "new-password").is_ok());
        assert_eq!(
            recover_master_password(&recovery_path, "user@example.com", &new_recovery_code)
                .unwrap()
                .as_str(),
            "new-password"
        );
    }

    #[test]
    fn replaces_email_and_rotates_recovery_code() {
        let directory = tempfile::tempdir().unwrap();
        let auth_path = directory.path().join("auth.json");
        let recovery_path = directory.path().join("recovery.json");

        register_user(&auth_path, "old@example.com", "master-password").unwrap();
        create_recovery_record(&recovery_path, "old@example.com", "master-password").unwrap();
        let new_recovery_code = replace_email(
            &auth_path,
            &recovery_path,
            "old@example.com",
            "new@example.com",
            "master-password",
        )
        .unwrap();

        assert!(login_user(&auth_path, "old@example.com", "master-password").is_err());
        assert!(login_user(&auth_path, "new@example.com", "master-password").is_ok());
        assert_eq!(
            recover_master_password(&recovery_path, "new@example.com", &new_recovery_code)
                .unwrap()
                .as_str(),
            "master-password"
        );
    }
}
