import { describe, expect, it } from 'vitest';

import { validateEmail, validateMasterPassword } from './validation';

describe('frontend authentication flow validation', () => {
  it('allows a complete registration payload', () => {
    const email = 'vault@example.com';
    const masterPassword = 'a secure workshop password';

    expect(validateEmail(email)).toBeNull();
    expect(validateMasterPassword(masterPassword)).toBeNull();
  });

  it('blocks empty login input before IPC calls', () => {
    expect(validateEmail('')).toBe('Email is required.');
    expect(validateMasterPassword('')).toBe('Master password is required.');
  });
});
