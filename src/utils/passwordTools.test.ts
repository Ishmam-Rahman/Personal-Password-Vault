import { describe, expect, it } from 'vitest';

import { evaluatePasswordStrength, generatePassword } from './passwordTools';

describe('password tools', () => {
  it('generates a strong password with required character groups', () => {
    const password = generatePassword(24);

    expect(password).toHaveLength(24);
    expect(password).toMatch(/[a-z]/);
    expect(password).toMatch(/[A-Z]/);
    expect(password).toMatch(/\d/);
    expect(password).toMatch(/[^A-Za-z0-9]/);
  });

  it('enforces a safe minimum generated password length', () => {
    expect(generatePassword(4)).toHaveLength(12);
  });

  it('reports weak and strong password strength', () => {
    expect(evaluatePasswordStrength('short').label).toBe('Weak');
    expect(evaluatePasswordStrength('Correct-Horse-42!').label).toBe('Strong');
  });
});
