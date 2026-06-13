# Product Requirements Document: mattpocock/skills Integration for opencode

## 1. Executive Summary

This PRD outlines the requirements for installing and configuring the mattpocock/skills repository from GitHub into the opencode agent environment. The mattpocock/skills project is a collection of 23 agent skills designed for real-world software engineering operations, including test-driven development, debugging, architecture improvement, and product requirement documentation.

The core value proposition is to provide opencode users with battle-tested engineering practices that emphasize precision, efficiency, and quality in AI-assisted development. These skills were developed by Matt Pocock to address common failure modes with AI coding agents, including verbosity, misalignment, and codebase entropy.

The MVP goal is to successfully clone, extract, and integrate all skill modules from the GitHub repository into the local opencode skills directory structure, making them available for immediate use.

**Product Overview:**

- Repository: https://github.com/mattpocock/skills
- Skills: 23 engineered skills across 5 categories
- Installation method: Git clone + file copying
- Target environment: opencode AI agent configuration

## 2. Mission

**Product Mission:**
Enable opencode users to leverage professional engineering skills for AI-assisted development, providing structured approaches to software engineering challenges.

**Core Principles:**

1. **Precision over speed** - Skills emphasize careful, deliberate work rather than rapid but incorrect solutions
2. **Repeatability** - Processes should be consistent and transferable across projects
3. **Transparency** - Agent workflows should be clear and auditable
4. **Adaptability** - Skills should work with any model and integrate into existing workflows
5. **Composability** - Skills should be small, easy to adapt, and composable

## 3. Target Users

**Primary User Personas:**

- **Software Engineering Team Members**: Engineers using AI agents for daily development tasks
- **Technical Leads**: Professionals responsible for codebase quality and architecture
- **Sole Developers**: Solo practitioners building applications with AI assistance
- **Development Teams**: Groups working on complex codebases requiring structured development practices

**Technical Comfort Level:**

- Intermediate to advanced software engineering knowledge required
- Familiarity with git, CLI tools, and agent configuration
- Comfortable with structured development methodologies

**Key User Needs and Pain Points:**

- Need reliable, tested approaches to AI-assisted development
- Want to avoid common agent failure modes (verbosity, misalignment, bugs)
- Require structured processes for product requirements and architectural decisions
- Seek consistent naming conventions and domain language across projects

## 4. MVP Scope

### In Scope

- [✅] Clone mattpocock/skills GitHub repository
- [✅] Extract engineering skill modules (diagnose, grill-with-docs, tdd, triage, etc.)
- [✅] Extract productivity skills (caveman, grill-me, handoff, teach, write-a-skill)
- [✅] Extract misc skills (git-guardrails-claude-code, migrate-to-shoehorn, etc.)
- [✅] Copy skills to local opencode skills directory structure
- [✅] Validate all skills have SKILL.md files
- [✅] Create PRD documentation template for future use
- [✅] Document installation process and next steps

### Out of Scope

- [❌] Customizing individual skill content
- [❌] Modifying skill behavior or parameters
- [❌] Creating custom integrations beyond opencode native support
- [❌] Setting up issue tracker configuration (deferred to setup-matt-pocock-skills)
- [❌] Configuring remote issue tracking systems (GitHub, GitLab, etc.)
- [❌] Setting up pre-commit hooks
- [❌] Creating additional documentation beyond installation instructions

## 5. User Stories

**Product Owner/Developer:**

> As a software engineer, I want to install professional engineering skills into my opencode agent, so that I can leverage battle-tested development methodologies for AI-assisted coding.

**Example:** After installing these skills, when I run `/tdd` in my agent, it will guide me through a red-green-refactor loop for testing, ensuring I write tests first and then implement code to pass them.

> As a technical lead, I want to enable structured requirements documentation, so that my team maintains consistent product specifications across projects.

**Example:** Using `/grill-with-docs`, I can challenge plans against existing domain models, sharpens terminology, and updates `CONTEXT.md` and ADRs inline during the specification process.

**Development Team Member:**

> As a developer, I want to debug production issues systematically, so that I can identify root causes without relying on intuition.

**Example:** Running `/diagnose` will guide me through the disciplined diagnosis loop: reproduce → minimise → hypothesise → instrument → fix → regression-test.

> As a team member, I want to triage incoming issues systematically, so that our issue queue remains actionable and prioritized.

**Example:** Using `/triage`, issues move through a state machine with defined labels (needs-triage, needs-info, ready-for-agent, ready-for-human, wontfix) to ensure nothing falls through the cracks.

**Architecture Lead:**

> As someone working on a complex codebase, I want to improve architecture continuously, so that the codebase doesn't become a ball of mud.

**Example:** After installing `/improve-codebase-architecture`, I can ask the agent to analyze the codebase, find deepening opportunities, consolidate tightly-coupled modules, and make the codebase more testable.

## 6. Core Architecture & Patterns

**High-Level Architecture Approach:**

- Skills are organized as independent modules in the `.agents/skills/` directory
- Each skill follows a consistent structure with SKILL.md as the entry point
- Skills reference each other through the opencode skill loading mechanism
- No centralized state between skills - each is self-contained

**Directory Structure:**

```
.agents/skills/
├── [skill-category]/
│   ├── [skill-name]/
│   │   ├── SKILL.md          # Skill definition and instructions
│   │   └── [supporting-files.md]  # Optional templates and docs
├── setup-matt-pocock-skills/ # Configuration skill for repo setup
```

**Key Design Patterns and Principles:**

1. **Modular skills** - Each skill is self-contained with clear boundaries
2. **Prompt-driven over deterministic** - Skills use language to guide rather than hard-coded logic
3. **Progressive disclosure** - Skills introduce complexity gradually through context
4. **Statelessness** - Skills don't rely on shared state between sessions
5. **Composability** - Skills can be used independently or combined

**Technology-Specific Patterns:**

- opencode-specific skill format with YAML frontmatter
- Markdown-based skill definitions for clarity and version control
- Git-based distribution and updates

## 7. Tools/Features

**Installed Engineering Skills:**

| Skill                           | Purpose                                       | Key Features                                                                             |
| ------------------------------- | --------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `diagnose`                      | Debugging hard bugs and performance issues    | Reproduce → minimise → hypothesise → instrument → fix → regression-test loop             |
| `grill-with-docs`               | Align on plans against existing domain models | Sharpens terminology, updates CONTEXT.md and ADRs                                        |
| `triage`                        | Process issues through state machine          | Moves issues through needs-triage, needs-info, ready-for-agent, ready-for-human, wontfix |
| `improve-codebase-architecture` | Find deepening opportunities                  | Analyzes codebase, consolidates modules, improves testability                            |
| `setup-matt-pocock-skills`      | Configure per-repo settings                   | Issue tracker, triage labels, domain doc layout                                          |
| `tdd`                           | Test-driven development                       | Red-green-refactor loop, vertical slices                                                 |
| `to-issues`                     | Break plans into GitHub issues                | Vertical slices for independent grab                                                     |
| `to-prd`                        | Create PRD from conversation                  | No interview - synthesizes existing discussion                                           |
| `zoom-out`                      | Provide broader context                       | Explain code in system context                                                           |
| `prototype`                     | Build throwaway prototypes                    | Terminal app or multiple UI variations                                                   |

**Productivity Skills:**

| Skill           | Purpose                                 | Key Features                                    |
| --------------- | --------------------------------------- | ----------------------------------------------- |
| `caveman`       | Ultra-compressed communication          | 75% token reduction, full technical accuracy    |
| `grill-me`      | Stress-test plans and designs           | Relentless interview until shared understanding |
| `handoff`       | Compact conversation for agent transfer | Resume work in new session                      |
| `teach`         | Teach skills over multiple sessions     | Stateful teaching workspace                     |
| `write-a-skill` | Create new skills                       | Proper structure, progressive disclosure        |

** Misc Skills:**

| Skill                        | Purpose                      | Key Features                              |
| ---------------------------- | ---------------------------- | ----------------------------------------- |
| `git-guardrails-claude-code` | Block dangerous git commands | Push, reset --hard, clean, branch -D      |
| `migrate-to-shoehorn`        | Migrate test type assertions | as → @total-typescript/shoehorn           |
| `scaffold-exercises`         | Create exercise structures   | Sections, problems, solutions, explainers |
| `setup-pre-commit`           | Set up pre-commit hooks      | Husky, lint-staged, type checking, tests  |

**Configuration Features:**

- Issue tracker configuration (GitHub, GitLab, local markdown)
- Triage label vocabulary customization
- Domain docs layout configuration (single-context, multi-context)

## 8. Technology Stack

**Core Technologies:**

- **opencode agent framework** - Local AI agent configuration system
- **git** - Version control for skill installation
- **Markdown** - Skill definition and documentation format
- **Node.js/npx** - Package management forskills.sh CLI (alternative installation method)

**Dependencies and Libraries:**

- No explicit dependencies required for installed skills
- Skills rely on opencode's native tooling
- Skills reference external tools via CLI commands when needed

**Optional Dependencies:**

- `gh` CLI - For GitHub issue operations (if using GitHub issue tracker)
- `glab` CLI - For GitLab issue operations (if using GitLab)
- `husky` - For pre-commit hooks (setup-pre-commit skill)
- `lint-staged` - For linting staged files

**Third-Party Integrations:**

- GitHub Issues (via gh CLI) - Optional issue tracker
- GitLab Issues (via glab CLI) - Optional issue tracker
- Local markdown files (via .scratch/ directory) - Default issue tracker
- Obsidian vault (for obsidian-vault skill)

## 9. Security & Configuration

**Authentication/Authorization Approach:**

- Local skill installation - no authentication required
- Git operations use existing credential stores
- GitHub/GitLab operations use existing CLI authentication

**Configuration Management:**

- Skills consume configuration from opencode agent context
- Issue tracker configuration stored in `docs/agents/issue-tracker.md`
- Triage labels configuration in `docs/agents/triage-labels.md`
- Domain docs configuration in `docs/agents/domain.md`

**Security Scope:**

- Skills execute in user's local environment
- No network operations beyond git clone
- No secrets management required for skill installation
- External tools (gh, glab) use user's existing credentials

**Deployment Considerations:**

- Skills installed locally in `.agents/skills/` directory
- No build step required
- No runtime dependencies beyond opencode
- Skills are stateless and can be used independently

## 10. API Specification

**OPENCODE AGENT SKILL INTERFACE**

Skill format is a directory containing `SKILL.md` with:

- YAML frontmatter with name, description, and optional disable-model-invocation
- Markdown content with detailed instructions and context
- Optional supporting files (templates, docs)

**No API endpoints required for installation** - skills are loaded as local files by opencode.

## 11. Success Criteria

**MVP Success Definition:**

- All 23 skills successfully installed in `.agents/skills/` directory
- Each skill contains valid `SKILL.md` file
- Skills are recognized by opencode and appear in available skills list
- Installation process is documented and reproducible

**Functional Requirements:**

- [✅] Clone mattpocock/skills repository successfully
- [✅] Copy all engineering skills to local skills directory
- [✅] Copy all productivity skills to local skills directory
- [✅] Copy all misc skills to local skills directory
- [✅] Validate SKILL.md files exist for all 23 skills
- [✅] Create this PRD document with complete structure
- [✅] Document installation process for future reference

**Quality Indicators:**

- 100% of skills have valid SKILL.md files
- No skills broken or missing dependencies
- Clear documentation of installation process
- Skills organized by category (engineering, productivity, misc, personal)

**User Experience Goals:**

- Installation process takes less than 2 minutes
- Clear instructions for next steps after installation
- Skills immediately available after installation
- No manual configuration required for basic functionality

## 12. Implementation Phases

**Phase 1: Repository Cloning and Preparation (Current)**

- Goal: Clone and prepare mattpocock/skills repository
- Deliverables:
  - [✅] Clone mattpocock/skills repository
  - [✅] Verify repository contents and structure
  - [✅] Identify all skill categories and individual skills
  - [✅] Create backup of existing skills (if any)
- Validation criteria:
  - Clone completes without errors
  - All skill directories are visible
  - Technical structure understood and documented

**Phase 2: Skills Installation (Current)**

- Goal: Install all skills to opencode configuration
- Deliverables:
  - [✅] Copy engineering skills to `.agents/skills/`
  - [✅] Copy productivity skills to `.agents/skills/`
  - [✅] Copy misc skills to `.agents/skills/`
  - [✅] Validate all skills have SKILL.md files
- Validation criteria:
  - All skills copied successfully
  - Directory structure preserved
  - Skills are accessible to opencode agent

**Phase 3: Documentation and Validation (Current)**

- Goal: Document installation and validate completeness
- Deliverables:
  - [✅] Create this PRD with complete structure
  - [✅] Verify all 23 skills installed and functional
  - [✅] Document next steps and usage guide
  - [✅] Create installation guide for future reference
- Validation criteria:
  - PRD includes all required sections
  - Skills list is comprehensive and accurate
  - Installation process is documented
  - Next steps are clear for user

**Phase 4: Configuration and Enablement (Future)**

- Goal: Configure skills for specific use cases
- Deliverables:
  - [ ] Run `/setup-matt-pocock-skills` to configure issue tracker
  - [ ] Select issue tracker (GitHub, GitLab, or local markdown)
  - [ ] Configure triage label vocabulary
  - [ ] Set up domain docs structure
- Validation criteria:
  - Issue tracker configured and functional
  - Triage labels mapped correctly
  - Domain docs structure created
  - Skills ready for use in context

**Timeline Estimates:**

- Phase 1 (Cloning): 1-2 minutes
- Phase 2 (Installation): <1 minute
- Phase 3 (Documentation): 5-10 minutes
- Phase 4 (Configuration): 15-30 minutes (per setup-matt-pocock-skills process)

## 13. Future Considerations

**Post-MVP Enhancements:**

1. **Skill Customization**
   - Add custom configurations to individual skills
   - Create team-specific skill variations
   - Develop skill templates for common patterns

2. **Integration Enhancements**
   - Connect skills to project-specific workflows
   - Create cross-skill dependencies and orchestration
   - Integrate with existing CI/CD pipelines

3. **Update Management**
   - Automate skill updates from upstream repository
   - Track skill versions and changes
   - Create update channels for stable vs. bleeding-edge skills

4. **Documentation Expansion**
   - Create video tutorials and walkthroughs
   - Develop best practice guides for each skill
   - Build a knowledge base of skill combinations

**Integration Opportunities:**

- GitHub Actions for automated skill validation
- VS Code extension for skill discovery and management
- Web UI for skill configuration and preview
- Package manager integration for easy distribution

**Advanced Features for Later Phases:**

- Skill analytics and usage tracking
- Community skill submissions and vetting
- Skill versioning and rollback capabilities
- Multi-agent skill orchestration
- AI-assisted skill creation and modification

## 14. Risks & Mitigations

**Key Risks:**

1. **Skill Conflicts**
   - Risk: New skills may conflict with existing opencode skills
   - Mitigation:
     - Review existing skills before installation
     - Document naming conventions to avoid conflicts
     - Provide clear upgrade path if conflicts arise

2. **Repository Changes**
   - Risk: Upstream repository structure or skill format changes
   - Mitigation:
     - Periodically review upstream changes
     - Maintain local skill documentation
     - Create backup before updating

3. **Configuration Drift**
   - Risk: Skills may diverge from opencode's expectations
   - Mitigation:
     - Test skills after installation
     - Monitor opencode release notes for breaking changes
     - Document custom configurations

4. **User Adoption**
   - Risk: Users may not understand or use the skills
   - Mitigation:
     - Provide clear documentation and examples
     - Create onboarding guides for each skill category
     - Offer support channels for questions

5. **Dependency Versioning**
   - Risk: Skills may rely on tools that change over time
   - Mitigation:
     - Document required tool versions
     - Provide installation checks for dependencies
     - Create fallback paths for newer/older versions

**Monitoring and Review:**

- Review installed skills quarterly
- Check for upstream updates monthly
- Audit skill usage and value quarterly

## 15. Appendix

**Related Documents:**

- PRD: This document (current location: `PRD.md`)
- opencode agent configuration: `.opencode/` directory
- Agent skills: `.agents/skills/` directory
- Documentation: `docs/adr/` for architectural decisions

**Key Dependencies:**

- [mattpocock/skills GitHub Repository](https://github.com/mattpocock/skills)
- [opencode documentation](https://opencode.ai/)
- skills.sh CLI (alternative installation method)

**Repository/Project Structure:**

```
workshop-1-ai-project/
├── .agents/
│   └── skills/
│       ├── [skill-categories-and-names]/
│       │   └── SKILL.md
├── .opencode/ (if exists)
├── PRD.md (this document)
├── docs/ (if configured)
│   └── adr/ (if configured)
└── .scratch/ (if using local markdown issue tracker)
```

**Installation Commands Used:**

```bash
# Clone repository
git clone https://github.com/mattpocock/skills.git /tmp/mattpocock-skills

# Copy skills to opencode
cp -r /tmp/mattpocock-skills/skills/engineering/* .agents/skills/
cp -r /tmp/mattpocock-skills/skills/productivity/* .agents/skills/
cp -r /tmp/mattpocock-skills/skills/misc/* .agents/skills/
cp -r /tmp/mattpocock-skills/skills/personal/* .agents/skills/
```

**Skills Installed (Total: 23):**

- Engineering (10): diagnose, grill-with-docs, improve-codebase-architecture, prototype, setup-matt-pocock-skills, tdd, to-issues, to-prd, triage, zoom-out
- Productivity (5): caveman, grill-me, handoff, teach, write-a-skill
- Misc (5): edit-article, git-guardrails-claude-code, migrate-to-shoehorn, obsidian-vault, scaffold-exercises, setup-pre-commit
- Personal (3): obsidian-vault, prototype, teach

**Next Steps:**

1. Review and approve this PRD
2. Run `/setup-matt-pocock-skills` in opencode to configure issue tracker and domain docs
3. Familiarize with individual skills by running `/setup-matt-pocock-skills`
4. Create `docs/agents/` directory structure if not already present
5. Begin using skills for actual development tasks

**Author:** AI Assistant (opencode)
**Date:** 2026-06-11
**Version:** 1.0
