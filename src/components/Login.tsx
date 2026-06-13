import { FormEvent, useState } from 'react';

import { loginUser } from '../utils/tauri';
import { validateEmail, validateMasterPassword } from '../utils/validation';

type LoginProps = {
  onAuthenticated: (email: string, recoveryCode?: string) => void;
  onRecoverVault: () => void;
  onSwitchMode: () => void;
};

export default function Login({
  onAuthenticated,
  onRecoverVault,
  onSwitchMode,
}: LoginProps) {
  const [email, setEmail] = useState('');
  const [masterPassword, setMasterPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [isSubmitting, setIsSubmitting] = useState(false);

  const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setError(null);

    const emailError = validateEmail(email);
    const passwordError = validateMasterPassword(masterPassword);

    if (emailError ?? passwordError) {
      setError(emailError ?? passwordError);
      return;
    }

    setIsSubmitting(true);

    try {
      const recoveryCode = await loginUser({ email, masterPassword });
      onAuthenticated(email, recoveryCode ?? undefined);
    } catch (submitError) {
      setError(
        submitError instanceof Error ? submitError.message : 'Login failed',
      );
    } finally {
      setIsSubmitting(false);
    }
  };

  return (
    <form className="auth-card" onSubmit={handleSubmit}>
      <div>
        <p className="eyebrow">Welcome back</p>
        <h2>Unlock your vault</h2>
      </div>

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
        Master password
        <input
          autoComplete="current-password"
          name="masterPassword"
          onChange={(event) => setMasterPassword(event.target.value)}
          placeholder="Enter master password"
          type="password"
          value={masterPassword}
        />
      </label>

      {error ? <p className="error-message">{error}</p> : null}

      <button className="primary-button" disabled={isSubmitting} type="submit">
        {isSubmitting ? 'Unlocking...' : 'Unlock vault'}
      </button>

      <button className="link-button" onClick={onSwitchMode} type="button">
        Need a vault? Create one
      </button>

      <button className="link-button" onClick={onRecoverVault} type="button">
        Lost your master password? Recover vault
      </button>
    </form>
  );
}
