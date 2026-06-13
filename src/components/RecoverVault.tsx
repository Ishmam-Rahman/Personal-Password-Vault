import { FormEvent, useState } from 'react';

import { recoverMasterPassword } from '../utils/tauri';
import { validateEmail, validateMasterPassword } from '../utils/validation';

type RecoverVaultProps = {
  onRecovered: (email: string, recoveryCode: string) => void;
  onSwitchMode: () => void;
};

export default function RecoverVault({
  onRecovered,
  onSwitchMode,
}: RecoverVaultProps) {
  const [email, setEmail] = useState('');
  const [recoveryCode, setRecoveryCode] = useState('');
  const [newMasterPassword, setNewMasterPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [isSubmitting, setIsSubmitting] = useState(false);

  const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setError(null);

    const emailError = validateEmail(email);
    const passwordError = validateMasterPassword(newMasterPassword);

    if (emailError ?? passwordError) {
      setError(emailError ?? passwordError);
      return;
    }

    if (!recoveryCode.trim()) {
      setError('Recovery code is required.');
      return;
    }

    if (newMasterPassword !== confirmPassword) {
      setError('New master passwords do not match.');
      return;
    }

    setIsSubmitting(true);

    try {
      const newRecoveryCode = await recoverMasterPassword({
        email,
        recoveryCode,
        newMasterPassword,
      });
      onRecovered(email, newRecoveryCode);
    } catch (submitError) {
      setError(
        submitError instanceof Error ? submitError.message : 'Recovery failed',
      );
    } finally {
      setIsSubmitting(false);
    }
  };

  return (
    <form className="auth-card" onSubmit={handleSubmit}>
      <div>
        <p className="eyebrow">Recovery</p>
        <h2>Reset your master password</h2>
      </div>

      <p className="muted">
        Use the recovery code shown when this vault was created. A new recovery
        code will replace the old one.
      </p>

      <label>
        Email
        <input
          autoComplete="email"
          name="email"
          onChange={(event) => setEmail(event.target.value)}
          placeholder="you@example.com"
          type="email"
          value={email}
        />
      </label>

      <label>
        Recovery code
        <input
          autoComplete="off"
          name="recoveryCode"
          onChange={(event) => setRecoveryCode(event.target.value)}
          placeholder="XXXXXXX-..."
          value={recoveryCode}
        />
      </label>

      <label>
        New master password
        <input
          autoComplete="new-password"
          name="newMasterPassword"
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
          name="confirmPassword"
          onChange={(event) => setConfirmPassword(event.target.value)}
          placeholder="Repeat new master password"
          type="password"
          value={confirmPassword}
        />
      </label>

      {error ? <p className="error-message">{error}</p> : null}

      <button className="primary-button" disabled={isSubmitting} type="submit">
        {isSubmitting ? 'Recovering...' : 'Reset and unlock vault'}
      </button>

      <button className="link-button" onClick={onSwitchMode} type="button">
        Return to sign in
      </button>
    </form>
  );
}
