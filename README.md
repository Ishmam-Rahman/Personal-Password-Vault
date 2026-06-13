# BITS Workshop 1: Agentic AI Coding

A hands-on workshop project for building a secure, minimalist desktop password manager with Tauri, Rust, React, and agentic AI coding workflows.

## Application

Vault Workshop is a local-first desktop password manager foundation. It includes:

- Tauri desktop shell with a Rust backend
- React and TypeScript frontend powered by Vite
- Registration and login with an Argon2-hashed master password
- Account settings for email updates and master password changes with re-authentication
- Login lockout after repeated failed attempts
- One-time recovery code for master password reset
- Recovery-code backfill for older vaults after the next successful login
- Recovery-code rotation from the unlocked vault if a code is missed or lost
- AES-256-GCM encrypted password vault storage
- Secure password generation with strength feedback
- Show/hide and copy controls for stored passwords after unlock
- Encrypted backup export and restore while the vault is unlocked
- Owner-only file permissions for local vault files on Unix systems
- Unit and integration tests for validation, auth, storage, encryption, CRUD, backup, and UI workflow flows

## Getting Started

Install Node.js and Rust, then run:

```bash
npm install
npm run tauri dev
```

## Development Commands

```bash
npm run dev
npm run tauri dev
npm run build
npm run lint
npm run typecheck
npm run test:unit
npm run test:integration
cd src-tauri && cargo test
```

## Project Structure

```text
src/                    React frontend
src/components/         Login, registration, and vault UI
src/utils/              Tauri IPC wrappers and validation helpers
src-tauri/              Tauri Rust backend
src-tauri/src/          Auth, encryption, storage, and password manager modules
docs/agents/            Domain context and ADRs for agent workflows
.agents/                Agent skills and implementation plans
```

## Workshop Overview

- **Goal:** Build a secure, minimalist desktop password manager using Tauri
- **Tools:** OpenCode, AI-assisted workflows, agentic skills
- **Approach:** Learn how AI agents can scaffold, iterate, and refine real-world applications

See [instructions.md](instructions.md) for the original setup guide and workshop prompt.
