use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::encryption::{self, EncryptedBlob};
use crate::storage;

pub const VAULT_FILE_NAME: &str = "vault.enc";
const BACKUP_FORMAT_VERSION: u8 = 1;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct PasswordEntry {
    pub id: String,
    pub label: String,
    pub username: String,
    pub password: String,
    pub notes: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PasswordEntryDraft {
    pub label: String,
    pub username: String,
    pub password: String,
    pub notes: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct VaultBackup {
    version: u8,
    encrypted_vault: EncryptedBlob,
}

#[derive(Debug, Error)]
pub enum PasswordManagerError {
    #[error("entry label is required")]
    MissingLabel,
    #[error("entry password is required")]
    MissingPassword,
    #[error("password entry was not found")]
    EntryNotFound,
    #[error("backup format is not supported")]
    UnsupportedBackupVersion,
    #[error("vault encryption failed: {0}")]
    Encryption(#[from] encryption::EncryptionError),
    #[error("vault storage failed: {0}")]
    Storage(#[from] storage::StorageError),
    #[error("vault serialization failed: {0}")]
    Serialize(#[from] serde_json::Error),
}

fn validate_entry(entry: &PasswordEntryDraft) -> Result<(), PasswordManagerError> {
    if entry.label.trim().is_empty() {
        return Err(PasswordManagerError::MissingLabel);
    }

    if entry.password.is_empty() {
        return Err(PasswordManagerError::MissingPassword);
    }

    Ok(())
}

pub fn load_entries(
    vault_path: &Path,
    master_password: &str,
) -> Result<Vec<PasswordEntry>, PasswordManagerError> {
    if !storage::file_exists(vault_path) {
        return Ok(Vec::new());
    }

    let contents = storage::read_file(vault_path)?;
    let blob: EncryptedBlob = serde_json::from_slice(&contents)?;
    let plaintext = encryption::decrypt_string(&blob, master_password)?;
    let entries = serde_json::from_str(&plaintext)?;

    Ok(entries)
}

pub fn save_entries(
    vault_path: &Path,
    master_password: &str,
    entries: &[PasswordEntry],
) -> Result<(), PasswordManagerError> {
    let plaintext = serde_json::to_string(entries)?;
    let encrypted = encryption::encrypt_string(&plaintext, master_password)?;
    let serialized = serde_json::to_vec_pretty(&encrypted)?;

    storage::write_secure_file(vault_path, &serialized)?;
    Ok(())
}

pub fn add_entry(
    vault_path: &Path,
    master_password: &str,
    draft: PasswordEntryDraft,
) -> Result<PasswordEntry, PasswordManagerError> {
    validate_entry(&draft)?;

    let mut entries = load_entries(vault_path, master_password)?;
    let entry = PasswordEntry {
        id: Uuid::new_v4().to_string(),
        label: draft.label.trim().to_string(),
        username: draft.username.trim().to_string(),
        password: draft.password,
        notes: draft.notes,
    };

    entries.push(entry.clone());
    save_entries(vault_path, master_password, &entries)?;

    Ok(entry)
}

pub fn update_entry(
    vault_path: &Path,
    master_password: &str,
    updated_entry: PasswordEntry,
) -> Result<PasswordEntry, PasswordManagerError> {
    validate_entry(&PasswordEntryDraft {
        label: updated_entry.label.clone(),
        username: updated_entry.username.clone(),
        password: updated_entry.password.clone(),
        notes: updated_entry.notes.clone(),
    })?;

    let mut entries = load_entries(vault_path, master_password)?;
    let entry = entries
        .iter_mut()
        .find(|entry| entry.id == updated_entry.id)
        .ok_or(PasswordManagerError::EntryNotFound)?;

    *entry = PasswordEntry {
        label: updated_entry.label.trim().to_string(),
        username: updated_entry.username.trim().to_string(),
        ..updated_entry
    };

    let saved_entry = entry.clone();
    save_entries(vault_path, master_password, &entries)?;

    Ok(saved_entry)
}

pub fn delete_entry(
    vault_path: &Path,
    master_password: &str,
    id: &str,
) -> Result<(), PasswordManagerError> {
    let mut entries = load_entries(vault_path, master_password)?;
    let original_len = entries.len();
    entries.retain(|entry| entry.id != id);

    if entries.len() == original_len {
        return Err(PasswordManagerError::EntryNotFound);
    }

    save_entries(vault_path, master_password, &entries)?;
    Ok(())
}

pub fn export_backup(vault_path: &Path) -> Result<String, PasswordManagerError> {
    let contents = storage::read_file(vault_path)?;
    let encrypted_vault: EncryptedBlob = serde_json::from_slice(&contents)?;
    let backup = VaultBackup {
        version: BACKUP_FORMAT_VERSION,
        encrypted_vault,
    };

    Ok(serde_json::to_string_pretty(&backup)?)
}

pub fn restore_backup(
    vault_path: &Path,
    master_password: &str,
    backup_json: &str,
) -> Result<Vec<PasswordEntry>, PasswordManagerError> {
    let backup: VaultBackup = serde_json::from_str(backup_json)?;

    if backup.version != BACKUP_FORMAT_VERSION {
        return Err(PasswordManagerError::UnsupportedBackupVersion);
    }

    let plaintext = encryption::decrypt_string(&backup.encrypted_vault, master_password)?;
    let entries: Vec<PasswordEntry> = serde_json::from_str(&plaintext)?;
    let serialized = serde_json::to_vec_pretty(&backup.encrypted_vault)?;

    storage::write_secure_file(vault_path, &serialized)?;
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::{
        add_entry, delete_entry, export_backup, load_entries, restore_backup, update_entry,
        PasswordEntryDraft,
    };

    fn draft(label: &str, password: &str) -> PasswordEntryDraft {
        PasswordEntryDraft {
            label: label.to_string(),
            username: "user".to_string(),
            password: password.to_string(),
            notes: "private note".to_string(),
        }
    }

    #[test]
    fn creates_reads_updates_and_deletes_entry() {
        let directory = tempfile::tempdir().unwrap();
        let vault_path = directory.path().join("vault.enc");

        let created = add_entry(&vault_path, "master-password", draft("GitHub", "secret")).unwrap();
        assert_eq!(
            load_entries(&vault_path, "master-password").unwrap(),
            vec![created.clone()]
        );

        let updated = update_entry(
            &vault_path,
            "master-password",
            super::PasswordEntry {
                label: "GitLab".to_string(),
                password: "new-secret".to_string(),
                ..created.clone()
            },
        )
        .unwrap();
        assert_eq!(updated.label, "GitLab");

        delete_entry(&vault_path, "master-password", &created.id).unwrap();
        assert!(load_entries(&vault_path, "master-password")
            .unwrap()
            .is_empty());
    }

    #[test]
    fn stores_entries_encrypted_at_rest() {
        let directory = tempfile::tempdir().unwrap();
        let vault_path = directory.path().join("vault.enc");

        add_entry(
            &vault_path,
            "master-password",
            draft("Bank", "plain-secret"),
        )
        .unwrap();
        let raw_file = std::fs::read_to_string(vault_path).unwrap();

        assert!(!raw_file.contains("plain-secret"));
        assert!(!raw_file.contains("Bank"));
    }

    #[test]
    fn rejects_empty_required_fields() {
        let directory = tempfile::tempdir().unwrap();
        let vault_path = directory.path().join("vault.enc");

        assert!(add_entry(&vault_path, "master-password", draft("", "secret")).is_err());
        assert!(add_entry(&vault_path, "master-password", draft("GitHub", "")).is_err());
    }

    #[test]
    fn exports_and_restores_encrypted_backup() {
        let source_directory = tempfile::tempdir().unwrap();
        let source_vault_path = source_directory.path().join("vault.enc");
        let restored_directory = tempfile::tempdir().unwrap();
        let restored_vault_path = restored_directory.path().join("vault.enc");

        let created = add_entry(
            &source_vault_path,
            "master-password",
            draft("Bank", "plain-secret"),
        )
        .unwrap();
        let backup = export_backup(&source_vault_path).unwrap();

        assert!(!backup.contains("plain-secret"));
        assert!(!backup.contains("Bank"));

        let restored_entries =
            restore_backup(&restored_vault_path, "master-password", &backup).unwrap();

        assert_eq!(restored_entries, vec![created]);
        assert_eq!(
            load_entries(&restored_vault_path, "master-password").unwrap(),
            restored_entries
        );
    }
}
