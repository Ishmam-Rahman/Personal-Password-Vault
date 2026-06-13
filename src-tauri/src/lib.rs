pub mod authentication;
pub mod encryption;
pub mod password_manager;
pub mod storage;

use std::path::PathBuf;
use std::sync::Mutex;

use password_manager::{PasswordEntry, PasswordEntryDraft};
use tauri::{AppHandle, State};
use tracing::info;
use zeroize::Zeroizing;

use crate::authentication::LoginRateLimiter;

struct Session {
    email: String,
    master_password: Zeroizing<String>,
}

#[derive(Default)]
pub struct AppState {
    session: Mutex<Option<Session>>,
    login_rate_limiter: Mutex<LoginRateLimiter>,
}

fn format_lockout_error(seconds: u64) -> String {
    format!("Too many failed login attempts. Try again in {seconds} seconds.")
}

fn app_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = app
        .path_resolver()
        .app_data_dir()
        .ok_or_else(|| "Unable to resolve application data directory".to_string())?;

    storage::ensure_directory(&data_dir).map_err(|error| error.to_string())?;
    Ok(data_dir)
}

fn session_master_password(state: &State<AppState>) -> Result<String, String> {
    let guard = state
        .session
        .lock()
        .map_err(|_| "Session lock poisoned".to_string())?;

    let session = guard
        .as_ref()
        .ok_or_else(|| "Vault is locked. Please log in.".to_string())?;

    Ok(session.master_password.to_string())
}

fn session_credentials(state: &State<AppState>) -> Result<(String, String), String> {
    let guard = state
        .session
        .lock()
        .map_err(|_| "Session lock poisoned".to_string())?;

    let session = guard
        .as_ref()
        .ok_or_else(|| "Vault is locked. Please log in.".to_string())?;

    Ok((session.email.clone(), session.master_password.to_string()))
}

#[tauri::command]
fn register_user(
    email: String,
    master_password: String,
    app: AppHandle,
    state: State<AppState>,
) -> Result<String, String> {
    let data_dir = app_data_dir(&app)?;
    let auth_path = data_dir.join(authentication::AUTH_FILE_NAME);
    let recovery_path = data_dir.join(authentication::RECOVERY_FILE_NAME);
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);

    authentication::register_user(&auth_path, &email, &master_password)
        .map_err(|error| error.to_string())?;
    let recovery_code =
        authentication::create_recovery_record(&recovery_path, &email, &master_password)
            .map_err(|error| error.to_string())?;
    password_manager::save_entries(&vault_path, &master_password, &[])
        .map_err(|error| error.to_string())?;

    let mut guard = state
        .session
        .lock()
        .map_err(|_| "Session lock poisoned".to_string())?;
    *guard = Some(Session {
        email: email.clone(),
        master_password: Zeroizing::new(master_password),
    });

    info!(email, "registered new local vault");
    Ok(recovery_code)
}

#[tauri::command]
fn login_user(
    email: String,
    master_password: String,
    app: AppHandle,
    state: State<AppState>,
) -> Result<Option<String>, String> {
    let data_dir = app_data_dir(&app)?;
    let auth_path = data_dir.join(authentication::AUTH_FILE_NAME);
    let recovery_path = data_dir.join(authentication::RECOVERY_FILE_NAME);

    {
        let mut limiter = state
            .login_rate_limiter
            .lock()
            .map_err(|_| "Login rate limiter lock poisoned".to_string())?;

        if let Err(remaining_lockout) = limiter.check_login_allowed() {
            return Err(format_lockout_error(remaining_lockout.as_secs().max(1)));
        }
    }

    if let Err(error) = authentication::login_user(&auth_path, &email, &master_password) {
        let mut limiter = state
            .login_rate_limiter
            .lock()
            .map_err(|_| "Login rate limiter lock poisoned".to_string())?;
        limiter.record_failed_attempt();

        return Err(error.to_string());
    }

    state
        .login_rate_limiter
        .lock()
        .map_err(|_| "Login rate limiter lock poisoned".to_string())?
        .record_successful_attempt();

    let mut guard = state
        .session
        .lock()
        .map_err(|_| "Session lock poisoned".to_string())?;
    *guard = Some(Session {
        email: email.clone(),
        master_password: Zeroizing::new(master_password),
    });

    let recovery_code = if storage::file_exists(&recovery_path) {
        None
    } else {
        Some(
            authentication::create_recovery_record(
                &recovery_path,
                &email,
                guard
                    .as_ref()
                    .ok_or_else(|| "Vault is locked. Please log in.".to_string())?
                    .master_password
                    .as_str(),
            )
            .map_err(|error| error.to_string())?,
        )
    };

    info!(email, "unlocked local vault");
    Ok(recovery_code)
}

#[tauri::command]
fn logout_user(state: State<AppState>) -> Result<(), String> {
    let mut guard = state
        .session
        .lock()
        .map_err(|_| "Session lock poisoned".to_string())?;

    if let Some(session) = guard.as_ref() {
        info!(email = session.email, "locked local vault");
    }

    *guard = None;
    Ok(())
}

#[tauri::command]
fn recover_master_password(
    email: String,
    recovery_code: String,
    new_master_password: String,
    app: AppHandle,
    state: State<AppState>,
) -> Result<String, String> {
    let data_dir = app_data_dir(&app)?;
    let auth_path = data_dir.join(authentication::AUTH_FILE_NAME);
    let recovery_path = data_dir.join(authentication::RECOVERY_FILE_NAME);
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);

    authentication::validate_credentials(&email, &new_master_password)
        .map_err(|error| error.to_string())?;
    if !storage::file_exists(&recovery_path) {
        if storage::file_exists(&auth_path) {
            return Err(
                "Recovery is not enabled for this vault. Log in with the current master password once to create a recovery code."
                    .to_string(),
            );
        }

        return Err("No vault is registered on this device.".to_string());
    }

    let old_master_password =
        authentication::recover_master_password(&recovery_path, &email, &recovery_code)
            .map_err(|error| error.to_string())?;
    let entries = password_manager::load_entries(&vault_path, old_master_password.as_str())
        .map_err(|error| error.to_string())?;

    password_manager::save_entries(&vault_path, &new_master_password, &entries)
        .map_err(|error| error.to_string())?;
    let new_recovery_code = authentication::replace_master_password(
        &auth_path,
        &recovery_path,
        &email,
        &new_master_password,
    )
    .map_err(|error| error.to_string())?;

    let mut guard = state
        .session
        .lock()
        .map_err(|_| "Session lock poisoned".to_string())?;
    *guard = Some(Session {
        email: email.clone(),
        master_password: Zeroizing::new(new_master_password),
    });

    state
        .login_rate_limiter
        .lock()
        .map_err(|_| "Login rate limiter lock poisoned".to_string())?
        .record_successful_attempt();

    info!(email, "recovered local vault with recovery code");
    Ok(new_recovery_code)
}

#[tauri::command]
fn rotate_recovery_code(app: AppHandle, state: State<AppState>) -> Result<String, String> {
    let data_dir = app_data_dir(&app)?;
    let recovery_path = data_dir.join(authentication::RECOVERY_FILE_NAME);
    let (email, master_password) = session_credentials(&state)?;

    let recovery_code =
        authentication::create_recovery_record(&recovery_path, &email, &master_password)
            .map_err(|error| error.to_string())?;

    info!(email, "rotated recovery code for local vault");
    Ok(recovery_code)
}

#[tauri::command]
fn update_email(
    new_email: String,
    current_master_password: String,
    app: AppHandle,
    state: State<AppState>,
) -> Result<String, String> {
    let data_dir = app_data_dir(&app)?;
    let auth_path = data_dir.join(authentication::AUTH_FILE_NAME);
    let recovery_path = data_dir.join(authentication::RECOVERY_FILE_NAME);
    let (current_email, _) = session_credentials(&state)?;
    let new_recovery_code = authentication::replace_email(
        &auth_path,
        &recovery_path,
        &current_email,
        &new_email,
        &current_master_password,
    )
    .map_err(|error| error.to_string())?;

    let mut guard = state
        .session
        .lock()
        .map_err(|_| "Session lock poisoned".to_string())?;
    *guard = Some(Session {
        email: new_email.clone(),
        master_password: Zeroizing::new(current_master_password),
    });

    info!(old_email = current_email, new_email, "updated vault email");
    Ok(new_recovery_code)
}

#[tauri::command]
fn change_master_password(
    current_master_password: String,
    new_master_password: String,
    app: AppHandle,
    state: State<AppState>,
) -> Result<String, String> {
    let data_dir = app_data_dir(&app)?;
    let auth_path = data_dir.join(authentication::AUTH_FILE_NAME);
    let recovery_path = data_dir.join(authentication::RECOVERY_FILE_NAME);
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);
    let (email, _) = session_credentials(&state)?;

    authentication::validate_credentials(&email, &new_master_password)
        .map_err(|error| error.to_string())?;
    authentication::login_user(&auth_path, &email, &current_master_password)
        .map_err(|error| error.to_string())?;
    let entries = password_manager::load_entries(&vault_path, &current_master_password)
        .map_err(|error| error.to_string())?;

    password_manager::save_entries(&vault_path, &new_master_password, &entries)
        .map_err(|error| error.to_string())?;
    let new_recovery_code = authentication::replace_master_password(
        &auth_path,
        &recovery_path,
        &email,
        &new_master_password,
    )
    .map_err(|error| error.to_string())?;

    let mut guard = state
        .session
        .lock()
        .map_err(|_| "Session lock poisoned".to_string())?;
    *guard = Some(Session {
        email: email.clone(),
        master_password: Zeroizing::new(new_master_password),
    });

    info!(email, "changed vault master password");
    Ok(new_recovery_code)
}

#[tauri::command]
fn list_passwords(app: AppHandle, state: State<AppState>) -> Result<Vec<PasswordEntry>, String> {
    let data_dir = app_data_dir(&app)?;
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);
    let master_password = session_master_password(&state)?;

    password_manager::load_entries(&vault_path, &master_password).map_err(|error| error.to_string())
}

#[tauri::command]
fn add_password(
    entry: PasswordEntryDraft,
    app: AppHandle,
    state: State<AppState>,
) -> Result<PasswordEntry, String> {
    let data_dir = app_data_dir(&app)?;
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);
    let master_password = session_master_password(&state)?;

    password_manager::add_entry(&vault_path, &master_password, entry)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn update_password(
    entry: PasswordEntry,
    app: AppHandle,
    state: State<AppState>,
) -> Result<PasswordEntry, String> {
    let data_dir = app_data_dir(&app)?;
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);
    let master_password = session_master_password(&state)?;

    password_manager::update_entry(&vault_path, &master_password, entry)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn delete_password(id: String, app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let data_dir = app_data_dir(&app)?;
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);
    let master_password = session_master_password(&state)?;

    password_manager::delete_entry(&vault_path, &master_password, &id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn export_backup(app: AppHandle, state: State<AppState>) -> Result<String, String> {
    let data_dir = app_data_dir(&app)?;
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);
    session_master_password(&state)?;

    password_manager::export_backup(&vault_path).map_err(|error| error.to_string())
}

#[tauri::command]
fn restore_backup(
    backup: String,
    app: AppHandle,
    state: State<AppState>,
) -> Result<Vec<PasswordEntry>, String> {
    let data_dir = app_data_dir(&app)?;
    let vault_path = data_dir.join(password_manager::VAULT_FILE_NAME);
    let master_password = session_master_password(&state)?;

    password_manager::restore_backup(&vault_path, &master_password, &backup)
        .map_err(|error| error.to_string())
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter("vault_workshop=info")
        .init();

    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            register_user,
            login_user,
            logout_user,
            recover_master_password,
            rotate_recovery_code,
            update_email,
            change_master_password,
            list_passwords,
            add_password,
            update_password,
            delete_password,
            export_backup,
            restore_backup
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Vault Workshop application");
}
