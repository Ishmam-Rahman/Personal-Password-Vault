# AGENTS.md

This file provides guidance to AI agents when working with code in this repository.

## Project Overview

This is a workshop project for **BITS Workshop 1: Agentic AI Coding**. The goal is to build a secure, minimalist desktop password manager using Tauri. This project explores modern AI-assisted development workflows using OpenCode and agentic skills for planning, testing, code review, and UI/UX design.

**Current Phase:** Tauri foundation implemented with React frontend, Rust backend, encrypted local vault storage, authentication, recovery-code reset, rate limiting, password generation, encrypted backup/restore, and tests.

---

## Tech Stack

| Technology                     | Purpose                                                     |
| ------------------------------ | ----------------------------------------------------------- |
| **Tauri**                      | Desktop application framework (Rust backend + Web frontend) |
| **Rust**                       | Backend system for secure password storage                  |
| **React/Next.js (or similar)** | Frontend UI framework                                       |
| **OpenCode**                   | AI coding interface and agent experience                    |
| **AI Skills**                  | Agentic workflows (grill-me, caveman, diagnose, tdd, etc.)  |
| **Node.js**                    | Frontend tooling and build process                          |

---

## Commands

### Development

```bash
# Install dependencies
npm install

# Start Tauri dev server
npm run tauri dev

# Start frontend dev server only
npm run dev

# Build Tauri application
npm run tauri build

# Run tests
npm test
npm run test:unit
npm run test:integration
cd src-tauri && cargo test

# Lint and format
npm run lint
npm run format
npm run typecheck
```

---

## Project Structure

```
workshop-1-ai-project/
├── .agents/                # AI agent configuration and skills
│   ├── AGENT-template.md   # Template for AGENTS.md files
│   └── skills/             # Agent skills (mattpocock/skills installed)
├── .opencode/              # OpenCode configuration
│   ├── agent/              # Agent configurations
│   └── commands/           # Custom commands (create-prd, create-rules, etc.)
├── src-tauri/              # Tauri backend
│   ├── src/
│   │   ├── main.rs         # Application entry point
│   │   ├── authentication.rs
│   │   ├── encryption.rs
│   │   ├── password_manager.rs
│   │   └── storage.rs
│   └── tauri.conf.json     # Tauri configuration
├── src/                    # Frontend source
│   ├── index.html
│   ├── App.tsx
│   ├── components/
│   └── utils/
├── docs/agents/            # Domain context and ADRs for agent workflows
├── package.json            # Node.js dependencies
├── PRD.md                  # Product Requirements Document
├── AGENTS.md               # This file - global agent rules
├── instructions.md         # Workshop setup guide
└── README.md               # Project overview

```

---

## Architecture

**Tauri Desktop Architecture:**

- **Backend (Rust):** Secure password storage, encryption, file I/O, system integration
- **Frontend (Web):** React/Vue/Svelte UI with Tauri API bindings
- **IPC (Inter-Process Communication):** Tauri's `invoke` and `emit` for frontend-backend communication

**Current Backend Modules:**

- `authentication.rs`: validates registration input, hashes master passwords with Argon2, verifies login attempts, supports login lockout helpers, and manages encrypted recovery-code records
- `encryption.rs`: derives AES-256 keys from the master password and encrypts/decrypts vault payloads with AES-256-GCM
- `storage.rs`: performs local file reads/writes and applies owner-only file permissions on Unix
- `password_manager.rs`: owns password entry CRUD and encrypted vault serialization

---

## Code Patterns

### Security-Critical Patterns

- **Encryption:** Use strong encryption algorithms (AES-256) for password storage
- **Memory Management:** Clear sensitive data from memory when no longer needed
- **File Permissions:** Secure file permissions for password storage files
- **Input Validation:** Validate all user inputs to prevent injection attacks
- **Key Derivation:** Use Argon2 for master password hashing and vault key derivation
- **Recovery:** Support reset by one-time recovery code; never display or persist plaintext master passwords
- **IPC Boundary:** Validate in the frontend for UX and again in Rust before persistence

### Frontend Patterns

- **Minimalist UI:** Clean, uncluttered interface for password manager
- **Accessibility:** Ensure keyboard navigation and screen reader support
- **State Management:** Use appropriate state management for secure data

### Testing Patterns

- **Unit Tests:** Test encryption, decryption, and storage functions
- **Integration Tests:** Verify Tauri API communication
- **E2E Tests:** Test complete user workflows (login, password management)
- **Current Coverage:** Rust unit tests cover encryption, auth, storage, password CRUD, rate limiting, recovery reset, and backup restore; Rust integration tests cover registration/login plus CRUD, recovery, and backup; frontend Vitest tests cover validation, password generation, and UI workflow behavior.

---

## AI Agent Skills

The following agentic skills are available in `.agents/skills/`:

| Skill                           | Purpose                                             |
| ------------------------------- | --------------------------------------------------- |
| `setup-matt-pocock-skills`      | Configure issue tracker, triage labels, domain docs |
| `tdd`                           | Test-driven development with red-green-refactor     |
| `diagnose`                      | Debugging and performance regression analysis       |
| `grill-with-docs`               | Align plans against domain model                    |
| `triage`                        | Process issues through state machine                |
| `improve-codebase-architecture` | Find deepening opportunities                        |
| `to-issues`                     | Break plans into GitHub issues                      |
| `to-prd`                        | Create PRD from conversation                        |
| `prototype`                     | Build throwaway prototypes                          |
| `caveman`                       | Ultra-compressed communication mode                 |
| `grill-me`                      | Stress-test plans and designs                       |
| `handoff`                       | Compact conversation for agent transfer             |
| `teach`                         | Teach skills over multiple sessions                 |
| `write-a-skill`                 | Create new skills                                   |

---

## Security Considerations

### passwords

- Store only encrypted passwords (never plaintext)
- Use strong encryption keys (AES-256)
- Implement proper key management
- Clear sensitive data from memory

### File Storage

- Store passwords in user's secure storage location
- Use appropriate file permissions
- Encrypt files at rest

### Authentication

- Implement master password with hashing (bcrypt, scrypt, argon2)
- Add rate limiting for login attempts
- Consider multi-factor authentication for future

---

## Key Files

| File                        | Purpose                                   |
| --------------------------- | ----------------------------------------- |
| `instructions.md`           | Workshop setup guide and prerequisites    |
| `README.md`                 | Project overview and getting started      |
| `PRD.md`                    | Product Requirements Document             |
| `opencode.jsonc`            | OpenCode configuration and model settings |
| `.agents/AGENT-template.md` | Template for creating AGENTS.md files     |

---

## OpenCode Configuration

**Model:** `qwen/qwen3.5-9b` via LM Studio at `http://localhost:1234/v1`

**OpenCode Location:** `.opencode/` directory contains:

- Agent configurations
- Custom commands (create-prd, create-rules, execute, plan-feature, prime)

---

## Development Workflow

1. **Planning:** Use `/grill-me` or `/grill-with-docs` to clarify requirements
2. **Architecture:** Create PRD with `/create-prd` or `/to-prd`
3. **Implementation:** Use `/tdd` for test-driven development
4. **Debugging:** Use `/diagnose` for complex issues
5. **Testing:** Run `/execute` or `/plan-feature` commands for testing workflows

---

## Next Steps

1. **Manual app validation** - Run `npm run tauri dev` and test registration, login, and password CRUD in the desktop window
2. **Desktop E2E automation** - Add browser/desktop automation against the full Tauri window, beyond current jsdom workflow tests
3. **Password visibility controls** - Add reveal/copy affordances with clear timeout behavior
4. **Multi-vault support** - Support more than one local vault per application data directory

---

## Notes

- **Security is priority** - Password manager requires robust security
- **Minimalist design** - Focus on clean, uncluttered UI
- **Agentic workflows** - Leverage AI skills for planning, testing, and debugging

@RTK.md
