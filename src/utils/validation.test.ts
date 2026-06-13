import { describe, expect, it } from 'vitest';

import { validateEmail, validateMasterPassword } from './validation';

describe('validation utilities', () => {
  it('accepts a valid email', () => {
    expect(validateEmail('user@example.com')).toBeNull();
  });

  it('rejects an invalid email', () => {
    expect(validateEmail('not-an-email')).toBe('Enter a valid email address.');
  });

  it('accepts a strong enough master password', () => {
    expect(validateMasterPassword('correct horse battery staple')).toBeNull();
  });

  it('rejects short master passwords', () => {
    expect(validateMasterPassword('short')).toBe(
      'Master password must be at least 8 characters.',
    );
  });
});
