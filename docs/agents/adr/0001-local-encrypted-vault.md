# ADR 0001: Local Encrypted Vault Storage

## Status

Accepted

## Context

The workshop application needs a simple, secure storage foundation without introducing a database or cloud synchronization in the first implementation slice.

## Decision

Store password entries in a local JSON-serialized vault encrypted with AES-256-GCM. Derive encryption keys from the master password with Argon2 and a fresh random salt per vault write. Store authentication metadata separately as an Argon2 password hash. Store recovery metadata separately as master-password material encrypted under a high-entropy recovery code shown once to the user.

## Consequences

- The implementation remains easy to inspect during the workshop.
- The vault file does not contain plaintext labels, usernames, passwords, or notes.
- Encrypted backup exports can reuse the same vault blob without exposing plaintext secrets.
- Master password recovery is a reset flow: the saved recovery code decrypts the previous vault key material locally, re-encrypts the vault with a new master password, and rotates the recovery code.
- The app currently supports one local vault per OS application data directory.
- Future work can add multi-vault support and richer desktop E2E automation without changing the frontend IPC shape significantly.
