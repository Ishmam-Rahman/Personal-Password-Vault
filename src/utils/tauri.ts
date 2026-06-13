import { invoke } from '@tauri-apps/api/tauri';

export type AuthPayload = {
  email: string;
  masterPassword: string;
};

export type RecoveryPayload = {
  email: string;
  recoveryCode: string;
  newMasterPassword: string;
};

export type UpdateEmailPayload = {
  newEmail: string;
  currentMasterPassword: string;
};

export type ChangeMasterPasswordPayload = {
  currentMasterPassword: string;
  newMasterPassword: string;
};

export type PasswordEntryDraft = {
  label: string;
  username: string;
  password: string;
  notes: string;
};

export type PasswordEntry = PasswordEntryDraft & {
  id: string;
};

async function callCommand<T>(
  command: string,
  payload?: Record<string, unknown>,
) {
  try {
    return await invoke<T>(command, payload);
  } catch (error) {
    throw new Error(
      typeof error === 'string' ? error : `Command ${command} failed`,
    );
  }
}

export function registerUser(payload: AuthPayload) {
  return callCommand<string>('register_user', payload);
}

export function loginUser(payload: AuthPayload) {
  return callCommand<string | null>('login_user', payload);
}

export function logoutUser() {
  return callCommand<void>('logout_user');
}

export function recoverMasterPassword(payload: RecoveryPayload) {
  return callCommand<string>('recover_master_password', payload);
}

export function rotateRecoveryCode() {
  return callCommand<string>('rotate_recovery_code');
}

export function updateEmail(payload: UpdateEmailPayload) {
  return callCommand<string>('update_email', payload);
}

export function changeMasterPassword(payload: ChangeMasterPasswordPayload) {
  return callCommand<string>('change_master_password', payload);
}

export function listPasswords() {
  return callCommand<PasswordEntry[]>('list_passwords');
}

export function addPassword(entry: PasswordEntryDraft) {
  return callCommand<PasswordEntry>('add_password', { entry });
}

export function updatePassword(entry: PasswordEntry) {
  return callCommand<PasswordEntry>('update_password', { entry });
}

export function deletePassword(id: string) {
  return callCommand<void>('delete_password', { id });
}

export function exportVaultBackup() {
  return callCommand<string>('export_backup');
}

export function restoreVaultBackup(backup: string) {
  return callCommand<PasswordEntry[]>('restore_backup', { backup });
}
