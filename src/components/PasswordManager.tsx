import { FormEvent, useEffect, useState } from 'react';

import {
  addPassword,
  changeMasterPassword,
  deletePassword,
  exportVaultBackup,
  listPasswords,
  PasswordEntry,
  PasswordEntryDraft,
  rotateRecoveryCode,
  restoreVaultBackup,
  updateEmail,
  updatePassword,
} from '../utils/tauri';
import {
  evaluatePasswordStrength,
  generatePassword,
} from '../utils/passwordTools';

type PasswordManagerProps = {
  email: string;
  onEmailUpdated: (email: string) => void;
  recoveryCode: string | null;
  onDismissRecoveryCode: () => void;
  onRecoveryCodeGenerated: (recoveryCode: string) => void;
  onLogout: () => void;
};

const emptyDraft: PasswordEntryDraft = {
  label: '',
  username: '',
  password: '',
  notes: '',
};

export default function PasswordManager({
  email,
  onEmailUpdated,
  recoveryCode,
  onDismissRecoveryCode,
  onRecoveryCodeGenerated,
  onLogout,
}: PasswordManagerProps) {
  const [entries, setEntries] = useState<PasswordEntry[]>([]);
  const [draft, setDraft] = useState<PasswordEntryDraft>(emptyDraft);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [backupText, setBackupText] = useState('');
  const [backupMessage, setBackupMessage] = useState<string | null>(null);
  const [isDraftPasswordVisible, setIsDraftPasswordVisible] = useState(false);
  const [visibleEntryIds, setVisibleEntryIds] = useState<Set<string>>(
    () => new Set(),
  );
  const [copyMessage, setCopyMessage] = useState<string | null>(null);
  const [newEmail, setNewEmail] = useState(email);
  const [emailMasterPassword, setEmailMasterPassword] = useState('');
  const [currentMasterPassword, setCurrentMasterPassword] = useState('');
  const [newMasterPassword, setNewMasterPassword] = useState('');
  const [confirmNewMasterPassword, setConfirmNewMasterPassword] = useState('');
  const [accountMessage, setAccountMessage] = useState<string | null>(null);

  const passwordStrength = evaluatePasswordStrength(draft.password);
  const strengthClassName = passwordStrength.label
    .toLowerCase()
    .replace(/\s+/g, '-');

  useEffect(() => {
    let isMounted = true;

    const loadEntries = async () => {
      setError(null);

      try {
        const loadedEntries = await listPasswords();

        if (isMounted) {
          setEntries(loadedEntries);
        }
      } catch (loadError) {
        if (isMounted) {
          setError(
            loadError instanceof Error
              ? loadError.message
              : 'Unable to load vault entries',
          );
        }
      } finally {
        if (isMounted) {
          setIsLoading(false);
        }
      }
    };

    void loadEntries();

    return () => {
      isMounted = false;
    };
  }, []);

  useEffect(() => {
    setNewEmail(email);
  }, [email]);

  const resetDraft = () => {
    setDraft(emptyDraft);
    setEditingId(null);
    setIsDraftPasswordVisible(false);
  };

  const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setError(null);

    if (!draft.label.trim() || !draft.password) {
      setError('Label and password are required.');
      return;
    }

    try {
      const savedEntry = editingId
        ? await updatePassword({ ...draft, id: editingId })
        : await addPassword(draft);

      setEntries((currentEntries) => {
        if (!editingId) {
          return [...currentEntries, savedEntry];
        }

        return currentEntries.map((entry) =>
          entry.id === editingId ? savedEntry : entry,
        );
      });
      resetDraft();
    } catch (saveError) {
      setError(
        saveError instanceof Error ? saveError.message : 'Unable to save entry',
      );
    }
  };

  const handleEdit = (entry: PasswordEntry) => {
    setEditingId(entry.id);
    setDraft({
      label: entry.label,
      username: entry.username,
      password: entry.password,
      notes: entry.notes,
    });
  };

  const handleDelete = async (id: string) => {
    setError(null);

    try {
      await deletePassword(id);
      setEntries((currentEntries) =>
        currentEntries.filter((entry) => entry.id !== id),
      );
      setVisibleEntryIds((currentIds) => {
        const nextIds = new Set(currentIds);
        nextIds.delete(id);
        return nextIds;
      });
    } catch (deleteError) {
      setError(
        deleteError instanceof Error
          ? deleteError.message
          : 'Unable to delete entry',
      );
    }
  };

  const handleGeneratePassword = () => {
    setDraft({ ...draft, password: generatePassword() });
  };

  const toggleEntryPassword = (id: string) => {
    setVisibleEntryIds((currentIds) => {
      const nextIds = new Set(currentIds);

      if (nextIds.has(id)) {
        nextIds.delete(id);
      } else {
        nextIds.add(id);
      }

      return nextIds;
    });
  };

  const handleCopyPassword = async (password: string) => {
    setError(null);
    setCopyMessage(null);

    if (!navigator.clipboard?.writeText) {
      setError('Clipboard is not available in this environment.');
      return;
    }

    try {
      await navigator.clipboard.writeText(password);
      setCopyMessage('Password copied to clipboard.');
    } catch {
      setError('Unable to copy password to clipboard.');
    }
  };

  const handleRotateRecoveryCode = async () => {
    setError(null);

    try {
      const newRecoveryCode = await rotateRecoveryCode();
      onRecoveryCodeGenerated(newRecoveryCode);
    } catch (recoveryError) {
      setError(
        recoveryError instanceof Error
          ? recoveryError.message
          : 'Unable to generate recovery code',
      );
    }
  };

  const handleUpdateEmail = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setError(null);
    setAccountMessage(null);

    if (!newEmail.trim()) {
      setError('New email is required.');
      return;
    }

    if (!emailMasterPassword) {
      setError('Current master password is required to update email.');
      return;
    }

    try {
      const newRecoveryCode = await updateEmail({
        newEmail,
        currentMasterPassword: emailMasterPassword,
      });
      onEmailUpdated(newEmail);
      onRecoveryCodeGenerated(newRecoveryCode);
      setEmailMasterPassword('');
      setAccountMessage('Email updated. Save the new recovery code.');
    } catch (accountError) {
      setError(
        accountError instanceof Error
          ? accountError.message
          : 'Unable to update email',
      );
    }
  };

  const handleChangeMasterPassword = async (
    event: FormEvent<HTMLFormElement>,
  ) => {
    event.preventDefault();
    setError(null);
    setAccountMessage(null);

    if (!currentMasterPassword) {
      setError('Current master password is required.');
      return;
    }

    if (newMasterPassword.length < 8) {
      setError('New master password must be at least 8 characters.');
      return;
    }

    if (newMasterPassword !== confirmNewMasterPassword) {
      setError('New master passwords do not match.');
      return;
    }

    try {
      const newRecoveryCode = await changeMasterPassword({
        currentMasterPassword,
        newMasterPassword,
      });
      onRecoveryCodeGenerated(newRecoveryCode);
      setCurrentMasterPassword('');
      setNewMasterPassword('');
      setConfirmNewMasterPassword('');
      setAccountMessage('Master password changed. Save the new recovery code.');
    } catch (accountError) {
      setError(
        accountError instanceof Error
          ? accountError.message
          : 'Unable to change master password',
      );
    }
  };

  const handleExportBackup = async () => {
    setError(null);
    setBackupMessage(null);

    try {
      const backup = await exportVaultBackup();
      setBackupText(backup);
      setBackupMessage('Encrypted backup ready. Store it somewhere safe.');
    } catch (backupError) {
      setError(
        backupError instanceof Error
          ? backupError.message
          : 'Unable to export encrypted backup',
      );
    }
  };

  const handleRestoreBackup = async () => {
    setError(null);
    setBackupMessage(null);

    if (!backupText.trim()) {
      setError('Paste an encrypted backup before restoring.');
      return;
    }

    try {
      const restoredEntries = await restoreVaultBackup(backupText);
      setEntries(restoredEntries);
      resetDraft();
      setBackupMessage('Encrypted backup restored.');
    } catch (backupError) {
      setError(
        backupError instanceof Error
          ? backupError.message
          : 'Unable to restore encrypted backup',
      );
    }
  };

  return (
    <div className="vault-view">
      <header className="vault-header">
        <div>
          <p className="eyebrow">Unlocked</p>
          <h2>{email}</h2>
        </div>
        <button className="secondary-button" onClick={onLogout} type="button">
          Lock vault
        </button>
      </header>

      {recoveryCode ? (
        <section className="recovery-card" aria-label="Recovery code">
          <div>
            <p className="eyebrow">Save this now</p>
            <h3>Recovery code</h3>
            <p className="muted">
              This code can reset your master password. It is shown once and
              replaces any previous recovery code.
            </p>
          </div>
          <code>{recoveryCode}</code>
          <button
            className="secondary-button"
            onClick={onDismissRecoveryCode}
            type="button"
          >
            I saved this code
          </button>
        </section>
      ) : (
        <section className="recovery-card" aria-label="Recovery management">
          <div>
            <p className="eyebrow">Recovery</p>
            <h3>Need a fresh recovery code?</h3>
            <p className="muted">
              Generate a new code if you missed or lost the previous one. This
              replaces the old recovery code.
            </p>
          </div>
          <button
            className="secondary-button"
            onClick={() => void handleRotateRecoveryCode()}
            type="button"
          >
            Generate new recovery code
          </button>
        </section>
      )}

      <section className="account-panel" aria-label="Account settings">
        <div>
          <p className="eyebrow">Account settings</p>
          <h3>Update email or master password</h3>
          <p className="muted">
            Confirm your current master password before account changes. A new
            recovery code replaces the old one after each change.
          </p>
        </div>

        <form className="account-form" onSubmit={handleUpdateEmail}>
          <h4>Update email</h4>
          <label>
            New email
            <input
              autoComplete="email"
              onChange={(event) => setNewEmail(event.target.value)}
              placeholder="you@example.com"
              type="email"
              value={newEmail}
            />
          </label>
          <label>
            Current master password
            <input
              autoComplete="current-password"
              onChange={(event) => setEmailMasterPassword(event.target.value)}
              placeholder="Confirm current master password"
              type="password"
              value={emailMasterPassword}
            />
          </label>
          <button className="secondary-button" type="submit">
            Update email
          </button>
        </form>

        <form className="account-form" onSubmit={handleChangeMasterPassword}>
          <h4>Change master password</h4>
          <label>
            Current master password
            <input
              autoComplete="current-password"
              onChange={(event) => setCurrentMasterPassword(event.target.value)}
              placeholder="Current master password"
              type="password"
              value={currentMasterPassword}
            />
          </label>
          <label>
            New master password
            <input
              autoComplete="new-password"
              onChange={(event) => setNewMasterPassword(event.target.value)}
              placeholder="At least 8 characters"
              type="password"
              value={newMasterPassword}
            />
          </label>
          <label>
            Confirm new master password
            <input
              autoComplete="new-password"
              onChange={(event) =>
                setConfirmNewMasterPassword(event.target.value)
              }
              placeholder="Repeat new master password"
              type="password"
              value={confirmNewMasterPassword}
            />
          </label>
          <button className="secondary-button" type="submit">
            Change master password
          </button>
        </form>

        {accountMessage ? (
          <p className="success-message">{accountMessage}</p>
        ) : null}
      </section>

      <form className="entry-form" onSubmit={handleSubmit}>
        <label>
          Label
          <input
            onChange={(event) =>
              setDraft({ ...draft, label: event.target.value })
            }
            placeholder="GitHub"
            value={draft.label}
          />
        </label>

        <label>
          Username
          <input
            onChange={(event) =>
              setDraft({ ...draft, username: event.target.value })
            }
            placeholder="octocat"
            value={draft.username}
          />
        </label>

        <label>
          Password
          <input
            onChange={(event) =>
              setDraft({ ...draft, password: event.target.value })
            }
            placeholder="Stored encrypted at rest"
            type={isDraftPasswordVisible ? 'text' : 'password'}
            value={draft.password}
          />
        </label>

        <div className="password-tools">
          <button
            className="secondary-button"
            onClick={handleGeneratePassword}
            type="button"
          >
            Generate strong password
          </button>
          <button
            className="secondary-button"
            onClick={() => setIsDraftPasswordVisible((isVisible) => !isVisible)}
            type="button"
          >
            {isDraftPasswordVisible ? 'Hide password' : 'Show password'}
          </button>
          <button
            className="secondary-button"
            onClick={() => void handleCopyPassword(draft.password)}
            type="button"
          >
            Copy password
          </button>
          <p className={`strength strength-${strengthClassName}`}>
            {passwordStrength.label}: {passwordStrength.feedback}
          </p>
        </div>

        <label>
          Notes
          <textarea
            onChange={(event) =>
              setDraft({ ...draft, notes: event.target.value })
            }
            placeholder="Recovery codes, URL, or other private notes"
            value={draft.notes}
          />
        </label>

        <div className="form-actions">
          <button className="primary-button" type="submit">
            {editingId ? 'Update entry' : 'Add entry'}
          </button>
          {editingId ? (
            <button
              className="secondary-button"
              onClick={resetDraft}
              type="button"
            >
              Cancel
            </button>
          ) : null}
        </div>
      </form>

      {error ? <p className="error-message">{error}</p> : null}
      {copyMessage ? <p className="success-message">{copyMessage}</p> : null}

      <section className="entry-list" aria-label="Stored passwords">
        {isLoading ? <p className="muted">Loading encrypted vault...</p> : null}
        {!isLoading && entries.length === 0 ? (
          <p className="muted">No passwords yet. Add your first entry.</p>
        ) : null}
        {entries.map((entry) => (
          <article className="entry-card" key={entry.id}>
            <div>
              <h3>{entry.label}</h3>
              <p>{entry.username || 'No username'}</p>
              <p className="entry-password">
                {visibleEntryIds.has(entry.id)
                  ? entry.password
                  : '••••••••••••'}
              </p>
            </div>
            <div className="entry-actions">
              <button
                className="secondary-button"
                onClick={() => toggleEntryPassword(entry.id)}
                type="button"
              >
                {visibleEntryIds.has(entry.id) ? 'Hide' : 'Show'}
              </button>
              <button
                className="secondary-button"
                onClick={() => void handleCopyPassword(entry.password)}
                type="button"
              >
                Copy
              </button>
              <button
                className="secondary-button"
                onClick={() => handleEdit(entry)}
                type="button"
              >
                Edit
              </button>
              <button
                className="danger-button"
                onClick={() => void handleDelete(entry.id)}
                type="button"
              >
                Delete
              </button>
            </div>
          </article>
        ))}
      </section>

      <section className="backup-panel" aria-label="Encrypted backup">
        <div>
          <p className="eyebrow">Backup</p>
          <h3>Encrypted export and restore</h3>
          <p className="muted">
            Backup text contains encrypted vault data only. Restore requires the
            current master password.
          </p>
        </div>

        <textarea
          aria-label="Encrypted backup text"
          onChange={(event) => setBackupText(event.target.value)}
          placeholder="Export or paste encrypted backup JSON"
          value={backupText}
        />

        <div className="form-actions">
          <button
            className="secondary-button"
            onClick={() => void handleExportBackup()}
            type="button"
          >
            Export encrypted backup
          </button>
          <button
            className="secondary-button"
            onClick={() => void handleRestoreBackup()}
            type="button"
          >
            Restore backup
          </button>
        </div>

        {backupMessage ? (
          <p className="success-message">{backupMessage}</p>
        ) : null}
      </section>
    </div>
  );
}
