export function validateEmail(email: string) {
  const normalizedEmail = email.trim();

  if (!normalizedEmail) {
    return 'Email is required.';
  }

  if (!/^\S+@\S+\.\S+$/.test(normalizedEmail)) {
    return 'Enter a valid email address.';
  }

  return null;
}

export function validateMasterPassword(password: string) {
  if (!password) {
    return 'Master password is required.';
  }

  if (password.length < 8) {
    return 'Master password must be at least 8 characters.';
  }

  return null;
}
