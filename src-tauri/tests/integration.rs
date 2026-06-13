use vault_workshop::authentication::{
    create_recovery_record, login_user, recover_master_password, register_user,
    replace_email, replace_master_password,
};
use vault_workshop::password_manager::{
    add_entry, delete_entry, export_backup, load_entries, restore_backup, save_entries,
    update_entry, PasswordEntry, PasswordEntryDraft,
};

#[test]
fn registration_login_and_password_crud_flow() {
    let directory = tempfile::tempdir().unwrap();
    let auth_path = directory.path().join("auth.json");
    let vault_path = directory.path().join("vault.enc");
    let master_password = "integration-master-password";

    register_user(&auth_path, "vault@example.com", master_password).unwrap();
    login_user(&auth_path, "vault@example.com", master_password).unwrap();

    let created = add_entry(
        &vault_path,
        master_password,
        PasswordEntryDraft {
            label: "Email".to_string(),
            username: "vault@example.com".to_string(),
            password: "unicode-🔐-password".to_string(),
            notes: "primary account".to_string(),
        },
    )
    .unwrap();

    assert_eq!(load_entries(&vault_path, master_password).unwrap().len(), 1);

    let updated = update_entry(
        &vault_path,
        master_password,
        PasswordEntry {
            notes: "rotated password".to_string(),
            ..created.clone()
        },
    )
    .unwrap();

    assert_eq!(updated.notes, "rotated password");

    delete_entry(&vault_path, master_password, &created.id).unwrap();
    assert!(load_entries(&vault_path, master_password)
        .unwrap()
        .is_empty());
}

#[test]
fn login_fails_with_incorrect_master_password() {
    let directory = tempfile::tempdir().unwrap();
    let auth_path = directory.path().join("auth.json");

    register_user(&auth_path, "vault@example.com", "correct-password").unwrap();

    assert!(login_user(&auth_path, "vault@example.com", "wrong-password").is_err());
}

#[test]
fn encrypted_backup_restores_password_entries() {
    let source_directory = tempfile::tempdir().unwrap();
    let source_vault_path = source_directory.path().join("vault.enc");
    let restored_directory = tempfile::tempdir().unwrap();
    let restored_vault_path = restored_directory.path().join("vault.enc");
    let master_password = "integration-master-password";

    let created = add_entry(
        &source_vault_path,
        master_password,
        PasswordEntryDraft {
            label: "Email".to_string(),
            username: "vault@example.com".to_string(),
            password: "backup-secret".to_string(),
            notes: "primary account".to_string(),
        },
    )
    .unwrap();

    let backup = export_backup(&source_vault_path).unwrap();

    assert!(!backup.contains("backup-secret"));
    assert_eq!(
        restore_backup(&restored_vault_path, master_password, &backup).unwrap(),
        vec![created.clone()]
    );
    assert_eq!(
        load_entries(&restored_vault_path, master_password).unwrap(),
        vec![created]
    );
}

#[test]
fn recovery_code_resets_master_password_without_losing_entries() {
    let directory = tempfile::tempdir().unwrap();
    let auth_path = directory.path().join("auth.json");
    let recovery_path = directory.path().join("recovery.json");
    let vault_path = directory.path().join("vault.enc");

    register_user(&auth_path, "vault@example.com", "old-master-password").unwrap();
    let recovery_code =
        create_recovery_record(&recovery_path, "vault@example.com", "old-master-password").unwrap();
    let created = add_entry(
        &vault_path,
        "old-master-password",
        PasswordEntryDraft {
            label: "Email".to_string(),
            username: "vault@example.com".to_string(),
            password: "account-secret".to_string(),
            notes: "recoverable account".to_string(),
        },
    )
    .unwrap();

    let old_master_password =
        recover_master_password(&recovery_path, "vault@example.com", &recovery_code).unwrap();
    let entries = load_entries(&vault_path, old_master_password.as_str()).unwrap();
    save_entries(&vault_path, "new-master-password", &entries).unwrap();
    let new_recovery_code = replace_master_password(
        &auth_path,
        &recovery_path,
        "vault@example.com",
        "new-master-password",
    )
    .unwrap();

    assert!(login_user(&auth_path, "vault@example.com", "old-master-password").is_err());
    assert!(login_user(&auth_path, "vault@example.com", "new-master-password").is_ok());
    assert_eq!(
        load_entries(&vault_path, "new-master-password").unwrap(),
        vec![created]
    );
    assert!(recover_master_password(&recovery_path, "vault@example.com", &recovery_code).is_err());
    assert_eq!(
        recover_master_password(&recovery_path, "vault@example.com", &new_recovery_code)
            .unwrap()
            .as_str(),
        "new-master-password"
    );
}

#[test]
fn account_settings_update_email_and_master_password_preserve_entries() {
    let directory = tempfile::tempdir().unwrap();
    let auth_path = directory.path().join("auth.json");
    let recovery_path = directory.path().join("recovery.json");
    let vault_path = directory.path().join("vault.enc");

    register_user(&auth_path, "old@example.com", "old-master-password").unwrap();
    create_recovery_record(&recovery_path, "old@example.com", "old-master-password").unwrap();
    let created = add_entry(
        &vault_path,
        "old-master-password",
        PasswordEntryDraft {
            label: "Email".to_string(),
            username: "old@example.com".to_string(),
            password: "account-secret".to_string(),
            notes: "account settings".to_string(),
        },
    )
    .unwrap();

    let email_recovery_code = replace_email(
        &auth_path,
        &recovery_path,
        "old@example.com",
        "new@example.com",
        "old-master-password",
    )
    .unwrap();

    assert!(login_user(&auth_path, "old@example.com", "old-master-password").is_err());
    assert!(login_user(&auth_path, "new@example.com", "old-master-password").is_ok());
    assert_eq!(
        recover_master_password(&recovery_path, "new@example.com", &email_recovery_code)
            .unwrap()
            .as_str(),
        "old-master-password"
    );

    let entries = load_entries(&vault_path, "old-master-password").unwrap();
    save_entries(&vault_path, "new-master-password", &entries).unwrap();
    replace_master_password(
        &auth_path,
        &recovery_path,
        "new@example.com",
        "new-master-password",
    )
    .unwrap();

    assert!(login_user(&auth_path, "new@example.com", "old-master-password").is_err());
    assert!(login_user(&auth_path, "new@example.com", "new-master-password").is_ok());
    assert_eq!(
        load_entries(&vault_path, "new-master-password").unwrap(),
        vec![created]
    );
}
