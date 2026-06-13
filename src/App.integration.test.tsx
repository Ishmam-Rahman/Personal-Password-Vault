import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import App from './App';
import * as tauri from './utils/tauri';

vi.mock('./utils/tauri', () => ({
  addPassword: vi.fn(),
  changeMasterPassword: vi.fn(),
  deletePassword: vi.fn(),
  exportVaultBackup: vi.fn(),
  listPasswords: vi.fn(),
  loginUser: vi.fn(),
  logoutUser: vi.fn(),
  recoverMasterPassword: vi.fn(),
  registerUser: vi.fn(),
  rotateRecoveryCode: vi.fn(),
  restoreVaultBackup: vi.fn(),
  updateEmail: vi.fn(),
  updatePassword: vi.fn(),
}));

const mockedTauri = vi.mocked(tauri);

describe('vault workflow', () => {
  const writeText = vi.fn();

  afterEach(() => {
    cleanup();
  });

  beforeEach(() => {
    vi.resetAllMocks();
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText },
    });

    mockedTauri.registerUser.mockResolvedValue('REGISTRATION-RECOVERY-CODE');
    mockedTauri.loginUser.mockResolvedValue(null);
    mockedTauri.logoutUser.mockResolvedValue(undefined);
    mockedTauri.recoverMasterPassword.mockResolvedValue(
      'ROTATED-RECOVERY-CODE',
    );
    mockedTauri.rotateRecoveryCode.mockResolvedValue('MANUAL-RECOVERY-CODE');
    mockedTauri.updateEmail.mockResolvedValue('EMAIL-RECOVERY-CODE');
    mockedTauri.changeMasterPassword.mockResolvedValue(
      'PASSWORD-RECOVERY-CODE',
    );
    mockedTauri.listPasswords.mockResolvedValue([]);
    mockedTauri.addPassword.mockImplementation(async (entry) => ({
      ...entry,
      id: 'entry-1',
    }));
    mockedTauri.updatePassword.mockImplementation(async (entry) => entry);
    mockedTauri.deletePassword.mockResolvedValue(undefined);
    mockedTauri.exportVaultBackup.mockResolvedValue('{"version":1}');
    writeText.mockResolvedValue(undefined);
    mockedTauri.restoreVaultBackup.mockResolvedValue([
      {
        id: 'restored-entry',
        label: 'Restored Email',
        username: 'vault@example.com',
        password: 'restored-secret',
        notes: 'from backup',
      },
    ]);
  });

  it('registers, manages passwords, backs up, restores, and locks the vault', async () => {
    render(<App />);

    fireEvent.click(screen.getByRole('button', { name: /create one/i }));
    fireEvent.change(screen.getByLabelText('Email'), {
      target: { value: 'vault@example.com' },
    });
    fireEvent.change(screen.getByLabelText('Master password'), {
      target: { value: 'master-password' },
    });
    fireEvent.change(screen.getByLabelText('Confirm master password'), {
      target: { value: 'master-password' },
    });
    fireEvent.click(screen.getByRole('button', { name: /create vault/i }));

    expect(await screen.findByText('vault@example.com')).toBeTruthy();
    expect(mockedTauri.registerUser).toHaveBeenCalledWith({
      email: 'vault@example.com',
      masterPassword: 'master-password',
    });
    expect(screen.getByText('REGISTRATION-RECOVERY-CODE')).toBeTruthy();
    await waitFor(() => expect(mockedTauri.listPasswords).toHaveBeenCalled());

    fireEvent.change(screen.getByLabelText('Label'), {
      target: { value: 'GitHub' },
    });
    fireEvent.change(screen.getByLabelText('Username'), {
      target: { value: 'octocat' },
    });
    fireEvent.change(screen.getByLabelText('Password'), {
      target: { value: 'Correct-Horse-42!' },
    });
    fireEvent.click(screen.getByRole('button', { name: /add entry/i }));

    expect(await screen.findByText('GitHub')).toBeTruthy();
    expect(mockedTauri.addPassword).toHaveBeenCalledWith({
      label: 'GitHub',
      username: 'octocat',
      password: 'Correct-Horse-42!',
      notes: '',
    });

    fireEvent.click(screen.getByRole('button', { name: 'Show' }));
    expect(screen.getByText('Correct-Horse-42!')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Copy' }));

    await waitFor(() =>
      expect(writeText).toHaveBeenCalledWith('Correct-Horse-42!'),
    );
    expect(screen.getByText(/password copied to clipboard/i)).toBeTruthy();

    fireEvent.click(screen.getByRole('button', { name: /edit/i }));
    expect(screen.getByLabelText('Password')).toHaveProperty(
      'type',
      'password',
    );
    fireEvent.click(screen.getByRole('button', { name: /show password/i }));
    expect(screen.getByLabelText('Password')).toHaveProperty('type', 'text');
    fireEvent.change(screen.getByLabelText('Label'), {
      target: { value: 'GitLab' },
    });
    fireEvent.click(screen.getByRole('button', { name: /update entry/i }));

    expect(await screen.findByText('GitLab')).toBeTruthy();
    expect(mockedTauri.updatePassword).toHaveBeenCalledWith({
      id: 'entry-1',
      label: 'GitLab',
      username: 'octocat',
      password: 'Correct-Horse-42!',
      notes: '',
    });

    fireEvent.click(
      screen.getByRole('button', { name: /export encrypted backup/i }),
    );

    expect(await screen.findByText(/encrypted backup ready/i)).toBeTruthy();
    expect(screen.getByLabelText('Encrypted backup text')).toHaveProperty(
      'value',
      '{"version":1}',
    );

    fireEvent.click(screen.getByRole('button', { name: /restore backup/i }));

    expect(await screen.findByText('Restored Email')).toBeTruthy();
    expect(mockedTauri.restoreVaultBackup).toHaveBeenCalledWith(
      '{"version":1}',
    );

    fireEvent.click(screen.getByRole('button', { name: /delete/i }));

    await waitFor(() =>
      expect(mockedTauri.deletePassword).toHaveBeenCalledWith('restored-entry'),
    );

    fireEvent.click(screen.getByRole('button', { name: /lock vault/i }));

    await waitFor(() => expect(mockedTauri.logoutUser).toHaveBeenCalled());
    expect(screen.getByText('Unlock your vault')).toBeTruthy();
  });

  it('recovers a vault with a recovery code and shows a rotated code', async () => {
    render(<App />);

    fireEvent.click(screen.getByRole('button', { name: /recover vault/i }));
    fireEvent.change(screen.getByLabelText('Email'), {
      target: { value: 'vault@example.com' },
    });
    fireEvent.change(screen.getByLabelText('Recovery code'), {
      target: { value: 'REGISTRATION-RECOVERY-CODE' },
    });
    fireEvent.change(screen.getByLabelText('New master password'), {
      target: { value: 'new-master-password' },
    });
    fireEvent.change(screen.getByLabelText('Confirm new master password'), {
      target: { value: 'new-master-password' },
    });
    fireEvent.click(
      screen.getByRole('button', { name: /reset and unlock vault/i }),
    );

    expect(await screen.findByText('vault@example.com')).toBeTruthy();
    expect(mockedTauri.recoverMasterPassword).toHaveBeenCalledWith({
      email: 'vault@example.com',
      recoveryCode: 'REGISTRATION-RECOVERY-CODE',
      newMasterPassword: 'new-master-password',
    });
    expect(screen.getByText('ROTATED-RECOVERY-CODE')).toBeTruthy();
    await waitFor(() => expect(mockedTauri.listPasswords).toHaveBeenCalled());
  });

  it('shows a recovery code when login enables recovery for an older vault', async () => {
    mockedTauri.loginUser.mockResolvedValue('MIGRATED-RECOVERY-CODE');

    render(<App />);

    fireEvent.change(screen.getByLabelText('Email'), {
      target: { value: 'vault@example.com' },
    });
    fireEvent.change(screen.getByLabelText('Master password'), {
      target: { value: 'master-password' },
    });
    fireEvent.click(screen.getByRole('button', { name: /unlock vault/i }));

    expect(await screen.findByText('vault@example.com')).toBeTruthy();
    expect(screen.getByText('MIGRATED-RECOVERY-CODE')).toBeTruthy();
  });

  it('generates a new recovery code while the vault is unlocked', async () => {
    render(<App />);

    fireEvent.change(screen.getByLabelText('Email'), {
      target: { value: 'vault@example.com' },
    });
    fireEvent.change(screen.getByLabelText('Master password'), {
      target: { value: 'master-password' },
    });
    fireEvent.click(screen.getByRole('button', { name: /unlock vault/i }));

    expect(await screen.findByText('vault@example.com')).toBeTruthy();
    fireEvent.click(
      screen.getByRole('button', { name: /generate new recovery code/i }),
    );

    expect(await screen.findByText('MANUAL-RECOVERY-CODE')).toBeTruthy();
    expect(mockedTauri.rotateRecoveryCode).toHaveBeenCalled();
  });

  it('updates account email and changes master password from settings', async () => {
    render(<App />);

    fireEvent.change(screen.getByLabelText('Email'), {
      target: { value: 'old@example.com' },
    });
    fireEvent.change(screen.getByLabelText('Master password'), {
      target: { value: 'old-master-password' },
    });
    fireEvent.click(screen.getByRole('button', { name: /unlock vault/i }));

    expect(await screen.findByText('old@example.com')).toBeTruthy();
    fireEvent.change(screen.getByLabelText('New email'), {
      target: { value: 'new@example.com' },
    });
    fireEvent.change(screen.getAllByLabelText('Current master password')[0], {
      target: { value: 'old-master-password' },
    });
    fireEvent.click(screen.getByRole('button', { name: /^update email$/i }));

    expect(await screen.findByText('new@example.com')).toBeTruthy();
    expect(mockedTauri.updateEmail).toHaveBeenCalledWith({
      newEmail: 'new@example.com',
      currentMasterPassword: 'old-master-password',
    });
    expect(screen.getByText('EMAIL-RECOVERY-CODE')).toBeTruthy();

    fireEvent.click(screen.getByRole('button', { name: /i saved this code/i }));
    fireEvent.change(screen.getAllByLabelText('Current master password')[1], {
      target: { value: 'old-master-password' },
    });
    fireEvent.change(screen.getByLabelText('New master password'), {
      target: { value: 'new-master-password' },
    });
    fireEvent.change(screen.getByLabelText('Confirm new master password'), {
      target: { value: 'new-master-password' },
    });
    fireEvent.click(
      screen.getByRole('button', { name: /^change master password$/i }),
    );

    expect(await screen.findByText('PASSWORD-RECOVERY-CODE')).toBeTruthy();
    expect(mockedTauri.changeMasterPassword).toHaveBeenCalledWith({
      currentMasterPassword: 'old-master-password',
      newMasterPassword: 'new-master-password',
    });
  });
});
