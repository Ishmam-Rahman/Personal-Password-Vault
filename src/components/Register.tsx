import { FormEvent, useState } from 'react';

import { registerUser } from '../utils/tauri';
import { validateEmail, validateMasterPassword } from '../utils/validation';

type RegisterProps = {
  onRegistered: (email: string, recoveryCode: string) => void;
  onSwitchMode: () => void;
};

export default function Register({
  onRegistered,
  onSwitchMode,
}: RegisterProps) {
  const [email, setEmail] = useState('');
  const [masterPassword, setMasterPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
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

    if (masterPassword !== confirmPassword) {
      setError('Master passwords do not match.');
      return;
    }

    setIsSubmitting(true);

    try {
      const recoveryCode = await registerUser({ email, masterPassword });
      onRegistered(email, recoveryCode);
    } catch (submitError) {
      setError(
        submitError instanceof Error
          ? submitError.message
          : 'Registration failed',
      );
    } finally {
      setIsSubmitting(false);
    }
  };

  return (
    <form className="auth-card" onSubmit={handleSubmit}>
      <div>
        <p className="eyebrow">First run</p>
        <h2>Create your encrypted vault</h2>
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
          autoComplete="new-password"
          name="masterPassword"
          onChange={(event) => setMasterPassword(event.target.value)}
          placeholder="At least 8 characters"
          type="password"
          value={masterPassword}
        />
      </label>

      <label>
        Confirm master password
        <input
          autoComplete="new-password"
          name="confirmPassword"
          onChange={(event) => setConfirmPassword(event.target.value)}
          placeholder="Repeat master password"
          type="password"
          value={confirmPassword}
        />
      </label>

      {error ? <p className="error-message">{error}</p> : null}

      <button className="primary-button" disabled={isSubmitting} type="submit">
        {isSubmitting ? 'Creating...' : 'Create vault'}
      </button>

      <button className="link-button" onClick={onSwitchMode} type="button">
        Already have a vault? Sign in
      </button>
    </form>
  );
}
