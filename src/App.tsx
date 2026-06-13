import { useState } from 'react';

import Login from './components/Login';
import PasswordManager from './components/PasswordManager';
import RecoverVault from './components/RecoverVault';
import Register from './components/Register';
import { logoutUser } from './utils/tauri';

type AuthMode = 'login' | 'register' | 'recover';

export default function App() {
  const [authMode, setAuthMode] = useState<AuthMode>('login');
  const [sessionEmail, setSessionEmail] = useState<string | null>(null);
  const [recoveryCode, setRecoveryCode] = useState<string | null>(null);
  const [sessionError, setSessionError] = useState<string | null>(null);

  const unlockVault = (email: string, newRecoveryCode?: string) => {
    setSessionEmail(email);
    setRecoveryCode(newRecoveryCode ?? null);
  };

  const handleLogout = async () => {
    setSessionError(null);

    try {
      await logoutUser();
      setSessionEmail(null);
      setRecoveryCode(null);
      setAuthMode('login');
    } catch (error) {
      setSessionError(error instanceof Error ? error.message : 'Logout failed');
    }
  };

  return (
    <main className="shell">
      <section className="hero" aria-label="Application summary">
        <p className="eyebrow">Local-first desktop vault</p>
        <h1>Minimal password storage with encrypted Tauri persistence.</h1>
        <p className="hero-copy">
          A workshop-ready password manager foundation using Argon2 for the
          master password and AES-256-GCM for vault entries at rest.
        </p>
        <div className="security-pills" aria-label="Security features">
          <span>Argon2 master password</span>
          <span>AES-256-GCM vault</span>
          <span>Owner-only file mode</span>
        </div>
      </section>

      <section className="panel" aria-live="polite">
        {sessionEmail ? (
          <PasswordManager
            email={sessionEmail}
            onDismissRecoveryCode={() => setRecoveryCode(null)}
            onEmailUpdated={setSessionEmail}
            onRecoveryCodeGenerated={setRecoveryCode}
            onLogout={handleLogout}
            recoveryCode={recoveryCode}
          />
        ) : authMode === 'login' ? (
          <Login
            onAuthenticated={unlockVault}
            onRecoverVault={() => setAuthMode('recover')}
            onSwitchMode={() => setAuthMode('register')}
          />
        ) : authMode === 'recover' ? (
          <RecoverVault
            onRecovered={unlockVault}
            onSwitchMode={() => setAuthMode('login')}
          />
        ) : (
          <Register
            onRegistered={unlockVault}
            onSwitchMode={() => setAuthMode('login')}
          />
        )}

        {sessionError ? <p className="error-message">{sessionError}</p> : null}
      </section>
    </main>
  );
}
