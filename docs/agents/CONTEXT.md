# Password Manager Domain Context

## Domain Language

- **Vault:** The encrypted local file containing password entries.
- **Master password:** The secret used to authenticate the user and derive the vault encryption key. It is never stored directly.
- **Auth record:** Local metadata containing the normalized email and Argon2 password hash.
- **Recovery code:** A high-entropy code shown once after registration or recovery. It can reset the master password but cannot retrieve it directly in the UI.
- **Recovery record:** Local metadata containing the normalized email and master-password material encrypted under the recovery code.
- **Password entry:** A single saved credential with label, username, password, and notes.
- **Account settings:** Unlocked vault actions for updating email or changing the master password after re-authenticating with the current master password.
- **Locked vault:** State where no master password is held in application session memory.
- **Unlocked vault:** State after successful login or registration where password CRUD commands can decrypt and re-encrypt the vault.
- **Encrypted backup:** A portable JSON envelope containing only the encrypted vault blob, restorable with the current master password.

## Security Rules

- Store password entries only inside the encrypted vault file.
- Hash the master password with Argon2 before persisting auth metadata.
- Store recovery material only encrypted under the user-held recovery code.
- Encrypt vault contents with AES-256-GCM and a fresh salt and nonce per write.
- Use owner-only file permissions for vault and auth files where the OS supports them.
- Validate user input before invoking backend storage operations.
- Apply a short lockout after repeated failed login attempts.
- Rotate the recovery code after every successful master password recovery.
- Backfill a recovery record after successful login if an older vault has auth data but no recovery data.
- Let an unlocked user rotate and view a fresh recovery code if the previous code was missed or lost.
- Require current master password confirmation before changing email or master password.
- Re-encrypt the vault and rotate recovery after master password changes.
- Rotate recovery after email changes because recovery records are email-bound.
- Export backups without plaintext labels, usernames, passwords, or notes.

## Current Architecture

- The frontend invokes Rust commands through Tauri IPC wrappers in `src/utils/tauri.ts`.
- Backend modules live in `src-tauri/src/` and are intentionally small:
  - `authentication.rs` owns registration, login verification, rate limiting helpers, and recovery-code records.
  - `encryption.rs` owns key derivation and AES-256-GCM operations.
  - `storage.rs` owns filesystem reads, writes, and permissions.
  - `password_manager.rs` owns vault serialization, password CRUD, and encrypted backup restore.
