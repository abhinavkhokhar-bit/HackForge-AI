# HackForge AI — Kiroween Demonstration Script (3–5 Minutes)

**Product:** HackForge AI — *Find the right opportunities. Prove your eligibility. Build a winning strategy.*  
**Target Duration:** 3.5–4.5 minutes  
**Pre-Demo Local Setup:**
1. PostgreSQL 16 running with all 13 migrations (`apps/api/migrations/*.sql`) and seeded catalog (`apps/api/scripts/seed_opportunities.sql`).
2. Rust Axum API running locally (`http://127.0.0.1:8080`, verified via `GET /api/v1/health`).
3. Next.js 15 frontend running locally (`http://localhost:3000`).
4. Authenticated demo user session active in browser (with an incomplete profile ready to demonstrate conservative missing-data behavior, or two pre-seeded profiles).

---

## Demonstration Sequence

### Step 1: Problem Statement & Product Promise (0:00 – 0:30)
- **Expected Screen:** Landing Dashboard (`/`)
- **Suggested Narration:**  
  *"Developers waste days on hackathons and grants only to discover too late that they're ineligible due to fine-print rules, or they build generic AI wrapper ideas with no connection to judging criteria. HackForge AI solves this with an evidence-first intelligence pipeline: deterministic eligibility screening, explainable matching, evidence-grounded strategy, and a persistent execution workspace."*
- **Expected Result:** Dashboard loads cleanly showing the editorial navigation bar (`Opportunities`, `Saved`, `Profile`) and product workflow overview.

### Step 2: Opportunity Catalog Discovery (0:30 – 0:55)
- **Action:** Navigate to `/opportunities` and apply a category/format filter (e.g. `hackathon`, `online`, or technology tag).
- **Expected Screen:** Opportunity Catalog (`/opportunities`)
- **Suggested Narration:**  
  *"Instead of noisy scraped listings, our catalog only surfaces curated opportunities in canonical public statuses (`published`, `active`, `submission_closed`), with verified deadlines, prize pools, and technology tags."*
- **Expected Result:** Filtered list of opportunities renders with honest status badges, deadlines, and prize amounts.

### Step 3: Opportunity Detail & Organizer Evidence (0:55 – 1:30)
- **Action:** Click an active opportunity to open `/opportunities/[id]`, then jump to the `#evidence` section.
- **Expected Screen:** Opportunity Detail (`/opportunities/[id]#evidence`)
- **Suggested Narration:**  
  *"Every requirement is backed by an explicit source record and verbatim excerpt from the organizer's official rules—with publisher attribution, canonical URL, and retrieval timestamp. Nothing is fabricated."*
- **Expected Result:** `OpportunitySource` records and `RequirementEvidence` verbatim quotes are displayed with source URLs and verification status.

### Step 4: Deterministic 3-State Eligibility Screening (1:30 – 2:10)
- **Action:** Click the `#eligibility` anchor or trigger an eligibility evaluation.
- **Expected Screen:** Eligibility Breakdown (`/opportunities/[id]#eligibility`)
- **Suggested Narration:**  
  *"Our deterministic Eligibility Engine evaluates each rule against the user's profile and outputs exactly one of three states: `ELIGIBLE`, `INELIGIBLE`, or `NEEDS_VERIFICATION`. Notice the critical invariant: missing or stale profile fields never pass silently—they explicitly flag what needs verification."*
- **Expected Result:** Overall 3-state badge renders alongside a rule-by-rule breakdown, human-readable explanations, source citations, and explicit missing-information warnings.

### Step 5: Explainable Matching & Coverage Confidence (2:10 – 2:45)
- **Action:** Scroll to `#matching` (or trigger match evaluation).
- **Expected Screen:** Compatibility Match Panel (`/opportunities/[id]#matching`)
- **Suggested Narration:**  
  *"Matching is separate from eligibility. Instead of an opaque AI percentage, HackForge breaks compatibility into four transparent dimensions—skills, technologies, experience level, and weekly time bandwidth—alongside a data-coverage percentage and confidence indicator."*
- **Expected Result:** Dimensional score (`0–100`), missing skills/requirements list, coverage percentage, and confidence level (`HIGH`/`MEDIUM`/`LOW`) render clearly.

### Step 6: Evidence-Grounded Strategy Intelligence (2:45 – 3:25)
- **Action:** Navigate to `#strategy` and click **Generate Strategy**.
- **Expected Screen:** Strategy Intelligence Panel (`/opportunities/[id]#strategy`)
- **Suggested Narration:**  
  *"Once you know you're eligible and a good fit, HackForge synthesizes a realistic MVP strategy: candidate concepts, differentiation analysis, technical architecture, MVP scope boundaries, and a requirement traceability matrix linking features directly back to organizer rules. If the optional Gemini adapter is offline or unconfigured, it falls back seamlessly to our pure deterministic engine."*
- **Expected Result:** Strategy renders with `generation_mode` (`DETERMINISTIC`, `AI_ASSISTED`, or `AI_FALLBACK`), advisory warnings if ineligible/unverified, concepts, MVP boundaries, and traceability matrix.

### Step 7: Execution Workspace & Persistent Progress (3:25 – 4:10)
- **Action:** Click **Initialize Execution Plan** to open `/execution-plans/[id]`. Toggle a task from `TODO` to `COMPLETED` and reload the page.
- **Expected Screen:** Execution Workspace (`/execution-plans/[id]`)
- **Suggested Narration:**  
  *"Strategy becomes action in the Execution Workspace. Milestones and checklist tasks are persisted in PostgreSQL under Row-Level Security. Completing a task recalculates deterministic sprint progress—and notice we explicitly separate sprint progress from verified organizer compliance."*
- **Expected Result:** Task status updates to `COMPLETED`, overall progress percentage recalculates deterministically from persisted backend state, and the updated state persists across a full browser reload.

### Step 8: Closing Differentiator (4:10 – 4:30)
- **Expected Screen:** Execution Workspace (`/execution-plans/[id]`)
- **Suggested Narration:**  
  *"HackForge AI is built for defensible, evidence-backed decisions—not generic AI guesses. Every eligibility check, match score, strategy claim, and execution milestone traces back to verifiable data and strict multi-tenant security."*

---

## Backup Plan (If External Services Are Unavailable)

1. **Gemini API Unavailable / No API Key (`GEMINI_API_KEY` unset):**
   - **Behavior:** `GeminiStrategyClient::from_env()` returns `None` (or falls back on timeout/HTTP error within 8s).
   - **Demo Action:** Proceed normally. Highlight that `generation_mode` honestly displays `DETERMINISTIC` or `AI_FALLBACK`, demonstrating the offline-resilient architecture.
2. **Supabase Auth Endpoint Unreachable:**
   - **Behavior:** Local API configured with `SUPABASE_AUTH_MODE=symmetric` (`HS256` with local dev secret) verifies locally minted test JWTs without outbound network calls.
   - **Demo Action:** Use a locally signed JWT for the demo user; all RLS policies (`hackforge_backend` role) operate identically against local PostgreSQL 16.
3. **Database Reset Needed Between Rehearsals:**
   - **Demo Action:** Run `psql` with `apps/api/scripts/seed_opportunities.sql` against the local disposable database to restore clean catalog fixtures.
