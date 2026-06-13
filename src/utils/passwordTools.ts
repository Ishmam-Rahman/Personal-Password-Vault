const lowercase = 'abcdefghijkmnopqrstuvwxyz';
const uppercase = 'ABCDEFGHJKLMNPQRSTUVWXYZ';
const digits = '23456789';
const symbols = '!@#$%^&*()-_=+[]{};:,.?';
const allCharacters = lowercase + uppercase + digits + symbols;

export type PasswordStrength = {
  score: number;
  label: string;
  feedback: string;
};

function randomIndex(length: number) {
  const values = new Uint32Array(1);
  crypto.getRandomValues(values);

  return values[0] % length;
}

function pickCharacter(characters: string) {
  return characters[randomIndex(characters.length)];
}

export function generatePassword(length = 20) {
  const safeLength = Math.max(length, 12);
  const characters = [
    pickCharacter(lowercase),
    pickCharacter(uppercase),
    pickCharacter(digits),
    pickCharacter(symbols),
  ];

  while (characters.length < safeLength) {
    characters.push(pickCharacter(allCharacters));
  }

  for (let index = characters.length - 1; index > 0; index -= 1) {
    const swapIndex = randomIndex(index + 1);
    [characters[index], characters[swapIndex]] = [
      characters[swapIndex],
      characters[index],
    ];
  }

  return characters.join('');
}

export function evaluatePasswordStrength(password: string): PasswordStrength {
  let score = 0;

  if (password.length >= 12) score += 1;
  if (password.length >= 16) score += 1;
  if (/[a-z]/.test(password) && /[A-Z]/.test(password)) score += 1;
  if (/\d/.test(password)) score += 1;
  if (/[^A-Za-z0-9]/.test(password)) score += 1;

  if (!password) {
    return {
      score: 0,
      label: 'No password',
      feedback: 'Add or generate a password for this entry.',
    };
  }

  if (score >= 5) {
    return {
      score,
      label: 'Strong',
      feedback: 'Good length and character variety.',
    };
  }

  if (score >= 3) {
    return {
      score,
      label: 'Moderate',
      feedback:
        'Use at least 16 characters with symbols for stronger protection.',
    };
  }

  return {
    score,
    label: 'Weak',
    feedback: 'Use a longer password with mixed case, numbers, and symbols.',
  };
}
