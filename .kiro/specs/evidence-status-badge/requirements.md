# Spec: Evidence Evaluation Status Badge on Eligibility Findings

**Status:** Approved  
**Kiro Session:** sess_2061c48a-d9f5-4b0d-b4af-72e1869123c9  
**Created:** 2026-12-03

---

## Background

HackForge AI's backend Rust eligibility engine already computes an `evidence_status`
(`VERIFIED_FRESH`, `MISSING_EVIDENCE`, `STALE_EVIDENCE`, `LOW_CONFIDENCE`,
`INVALID_SOURCE`, `CONTRADICTORY_EVIDENCE`) for every `RequirementFinding` in an
eligibility assessment. This field is:

- Computed deterministically in `crates/domain/src/eligibility.rs` → `EvidencePolicy`
- Serialised in the JSON response from `POST /api/v1/opportunities/:id/eligibility-assessment`
- Typed in `apps/web/src/lib/api.ts` as `EvidenceEvaluationStatus` on `RequirementFinding`

**Gap verified by code inspection (2026-12-03):**  
The `evidence_status` field is returned by the backend and typed in the client, but it is
**never rendered** in `apps/web/src/app/opportunities/[id]/page.tsx`.  
The finding card shows evidence citations but users cannot see at a glance whether the
backing evidence is verified-fresh, stale, missing, or low-confidence — the very
information the Evidence and Trust Layer (Module F) is built to surface.

---

## Requirements

### FR-1: Evidence Status Badge per Finding
Each `RequirementFinding` card inside the Eligibility Assessment section MUST display the
`evidence_status` value as a colour-coded badge alongside the existing evidence citation block.

### FR-2: Badge Colour Semantics
The badge colour MUST correspond to the trust level of the evidence:

| `evidence_status`         | Badge colour token         | Label shown       |
|---------------------------|----------------------------|-------------------|
| `VERIFIED_FRESH`          | Emerald (green)            | Verified Fresh    |
| `MISSING_EVIDENCE`        | Rose (red)                 | No Evidence       |
| `STALE_EVIDENCE`          | Amber (yellow)             | Stale Evidence    |
| `LOW_CONFIDENCE`          | Amber (yellow)             | Low Confidence    |
| `INVALID_SOURCE`          | Rose (red)                 | Invalid Source    |
| `CONTRADICTORY_EVIDENCE`  | Rose (red)                 | Contradictory     |

### FR-3: Badge Placement
The badge MUST appear in the evidence citation sub-block within the finding card — directly
above the verbatim blockquote (or above the "No primary evidence citation" notice when
`has_evidence` is false). It MUST NOT replace any existing content.

### FR-4: Tooltip / Accessible Label
Each badge MUST include a `title` attribute (HTML tooltip) with a one-sentence explanation
of what the status means so that the UI stays compact while remaining self-documenting.

### FR-5: No Backend Change Required
This is a pure frontend change. The backend already returns `evidence_status`. No Rust
source files, database migrations, or API contracts need modification.

### FR-6: Preserve Existing Playwright Tests
The existing 10-journey Playwright test file (`apps/web/e2e/journeys.spec.ts`) MUST NOT
be modified. The badge renders inside the existing DOM structure and does not break any
existing test selectors.

### FR-7: TypeScript Validity
The changed file MUST continue to pass `tsc --noEmit` with 0 errors. The
`EvidenceEvaluationStatus` type is already defined in `lib/api.ts` and covers all badge
states.

---

## Out of Scope

- No backend Rust changes.
- No database migrations.
- No new API endpoints.
- No changes to `execution_repository_tests.rs`.
- No changes to Playwright spec.
- No changes to any authenticated or authorization flow.
