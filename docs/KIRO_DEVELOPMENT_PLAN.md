# HackForge AI — Kiro Development Plan & Strategy

> **Status: DESIGNED (Pre-Implementation Specification)**  
> *Notice: This document defines the development plan, steering rules, and agent hook specifications for subsequent Kiro-driven implementation. No Kiro directories or implementation artifacts have been generated.*

## 1. Development Principles & Integrity Statement

**Important Operational Notice:**
This project is prepared for the **Kiroween 2026 Hackathon**. In strict adherence to hackathon integrity and the project requirements:
1. **Zero Fabrication:** We do **not** simulate fake Kiro runs, generate mock `.kiro` directories, or claim that architectural documents produced in this turn were created by Kiro.
2. **Kiro as the Implementation Driver:** Kiro will be used directly and separately by the engineering team to execute the spec-driven implementation based on the blueprints documented here.
3. **Spec-Driven Handover:** This repository's `docs/` directory is designed to serve as the unambiguous, machine-readable specification that Kiro's autonomous agents will ingest.

---

## 2. Kiro Spec-Driven Engineering Workflow

Kiro operates most effectively when provided structured, unambiguous specifications that follow the **Requirements $\to$ Design $\to$ Tasks** methodology.

```mermaid
flowchart TD
    subgraph BlueprintLayer ["Architectural Blueprint (Current Phase)"]
        PRD["docs/PRODUCT_REQUIREMENTS.md"]
        SysArch["docs/SYSTEM_ARCHITECTURE.md"]
        DBSchema["docs/DATABASE_DESIGN.md"]
        APIContracts["docs/API_CONTRACTS.md"]
    end

    subgraph KiroIngestion ["Kiro Spec Ingestion & Setup"]
        KiroSteering["Kiro Steering Rules (.kiro/steering/)"]
        KiroSpecs["Kiro Feature Specs (.kiro/specs/)"]
        KiroTasks["Kiro Task Breakdown (.kiro/tasks/)"]
    end

    subgraph KiroExecution ["Kiro Autonomous Implementation"]
        AgentHooks["Agent Hooks (Pre-commit / Post-edit)"]
        DomainWorker["Kiro Rust Domain Worker"]
        UIWorker["Kiro Frontend Worker"]
        VerifyWorker["Kiro Property & E2E Verifier"]
    end

    subgraph QualityFeedback ["Continuous Quality Loop"]
        CargoClippy["cargo clippy & cargo test"]
        ProptestRun["proptest Invariant Execution"]
        PlaywrightRun["Playwright E2E Verification"]
    end

    BlueprintLayer --> KiroIngestion
    KiroIngestion --> KiroExecution
    KiroExecution --> QualityFeedback
    QualityFeedback -->|Diagnostics & Failures| KiroExecution
```

---

## 3. Steering Documents Strategy

When initializing Kiro in the workspace, the team will establish targeted steering documents within Kiro's steering configuration:

### 3.1 `steering/rust-standards.md`
- **Compiler Invariant:** Rust 2021 edition (stable 1.82+). Zero compiler warnings tolerated (`-D warnings`).
- **Idiomatic Error Handling:** Use `thiserror` for internal domain errors and `axum::response::IntoResponse` mapping to RFC 7807 problem details. Never call `unwrap()` or `expect()` in production execution paths.
- **Async Invariant:** Pure CPU-bound calculations (eligibility evaluation, match score math) must be synchronous and non-blocking. Database and network I/O must use `tokio` and `sqlx`.
- **Compile-Time Safety:** All SQL queries must be compiled with `sqlx::query!` or `sqlx::query_as!` to prevent runtime schema drift.

### 3.2 `steering/frontend-standards.md`
- **Framework:** Next.js 15+ App Router with React Server Components as default.
- **Styling:** Tailwind CSS with shadcn/ui primitives. Adhere to Apple-inspired editorial typography, neutral palettes, and strict dark/light theme consistency.
- **Type Safety:** Zero use of `any` or `as unknown as T`. All external payloads must be validated at the boundary using Zod schemas.

---

## 4. Agent Hooks Strategy

Kiro's agent hooks automate verification during autonomous coding loops:

1. **Post-File-Edit Hook (Rust):**
   - Automatically executes `cargo fmt --check` and `cargo check --tests` after modifying any `.rs` file.
   - If syntax errors or borrow-checker violations occur, Kiro receives the compiler diagnostics immediately in its turn context to auto-remediate.
2. **Post-File-Edit Hook (TypeScript):**
   - Automatically runs `npx tsc --noEmit` and `npm run lint:fix`.
3. **Pre-Task-Completion Hook:**
   - Runs `cargo test` and `proptest` suites for the touched crate.
   - Requires zero failures before Kiro can mark a task as resolved.

---

## 5. Custom Agent Roles for Kiro

To prevent context bloat and ensure separation of concerns, the Kiro workflow will define specialized subagent profiles:

| Agent Role | Scope & Tools | Primary Deliverable |
| :--- | :--- | :--- |
| **`spec-architect`** | Read `docs/`, generate fine-grained Kiro task lists with acceptance criteria | Markdown task files with explicit dependency graphs |
| **`rust-core-engineer`** | Write Rust domain modules, SQLx repositories, and Axum handlers | Production Rust code with 100% Clippy compliance |
| **`proptest-verifier`** | Generate and execute property-based invariant test suites | Proptest suites in `crates/eligibility` and `crates/matching` |
| **`frontend-engineer`** | Write Next.js App Router pages, shadcn/ui components, and Zod schemas | Responsive, accessible React components with clean UX |
| **`security-auditor`** | Audit RLS policies, input boundaries, JWT verification, and SSRF defenses | Security regression tests and vulnerability clearance |

---

## 6. Model Context Protocol (MCP) Integration

Kiro will be equipped with specialized MCP servers to enhance implementation speed and ground development in live reality:

1. **PostgreSQL / Supabase MCP:**
   - Enables Kiro to inspect the live PostgreSQL schema, test RLS policies directly, and verify migration execution without guessing.
2. **Chrome DevTools MCP:**
   - Enables Kiro to launch headless Chrome, inspect rendered Next.js DOM states, verify contrast ratios and WCAG accessibility, and audit network requests and console errors.
3. **GitHub MCP:**
   - Manages atomic pull requests, links issue tasks, and tracks commit diffs against acceptance criteria.

---

## 7. Concrete Next Steps for Kiro Launch

When opening this repository in Kiro, execute the following staged sequence:
1. **Initialize Project:** Run `cargo new --bin server` and `npx create-next-app@latest web` inside their designated subdirectories.
2. **Bootstrap Steering:** Populate `.kiro/steering/` with `rust-standards.md`, `frontend-standards.md`, and `security-rules.md`.
3. **Ingest Specs:** Load `docs/PRODUCT_REQUIREMENTS.md` and `docs/DATABASE_DESIGN.md` into Kiro's spec engine.
4. **Execute Phase 1 Tasks:** Direct Kiro to generate the database migrations and pure eligibility engine first, verifying with `cargo test` and `proptest`.
