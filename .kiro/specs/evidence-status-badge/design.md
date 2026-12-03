# Design: Evidence Evaluation Status Badge

**Status:** Approved  
**Spec:** evidence-status-badge/requirements.md

---

## 1. Affected Components

| Component | Change type |
|-----------|-------------|
| `apps/web/src/app/opportunities/[id]/page.tsx` | Add badge rendering inside eligibility finding card |
| `apps/web/src/app/opportunities/[id]/page.tsx` | Add `evidenceStatusMeta` helper function |

No other files change.

---

## 2. Data Flow (unchanged)

```
POST /api/v1/opportunities/:id/eligibility-assessment
  → Rust domain: evaluate_rule_with_policy()
  → returns RequirementFinding { evidence_status: EvidenceEvaluationStatus, ... }
  → JSON response body
  → TypeScript handleResponse<EligibilityAssessment>()
  → setAssessment(result)         [React state]
  → assessment.detailed_findings  [array]
  → RequirementFinding.evidence_status  ← **currently unused in JSX**
```

The only change is in the final rendering step: the `evidence_status` value that already
sits in React state is mapped to a badge in JSX.

---

## 3. Helper Function

A pure, side-effect-free helper function `evidenceStatusMeta` is added in the component
file (above the return statement). It maps an `EvidenceEvaluationStatus` string to a
display object:

```typescript
interface EvidenceStatusDisplay {
  label: string;
  classes: string;      // Tailwind classes for the badge
  tooltip: string;      // HTML title attribute text
}

function evidenceStatusMeta(status: EvidenceEvaluationStatus | undefined): EvidenceStatusDisplay {
  switch (status) {
    case "VERIFIED_FRESH":
      return {
        label: "Verified Fresh",
        classes: "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border-emerald-500/20",
        tooltip: "Evidence was retrieved from a verified source within the freshness window.",
      };
    case "MISSING_EVIDENCE":
      return {
        label: "No Evidence",
        classes: "bg-rose-500/10 text-rose-600 dark:text-rose-400 border-rose-500/20",
        tooltip: "No primary evidence citation is attached to this requirement.",
      };
    case "STALE_EVIDENCE":
      return {
        label: "Stale Evidence",
        classes: "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20",
        tooltip: "Evidence verification timestamp exceeds the freshness policy limit (180 days).",
      };
    case "LOW_CONFIDENCE":
      return {
        label: "Low Confidence",
        classes: "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20",
        tooltip: "Evidence confidence level is below the required threshold for mandatory rules.",
      };
    case "INVALID_SOURCE":
      return {
        label: "Invalid Source",
        classes: "bg-rose-500/10 text-rose-600 dark:text-rose-400 border-rose-500/20",
        tooltip: "Evidence source URL is missing, rejected, or failed validation.",
      };
    case "CONTRADICTORY_EVIDENCE":
      return {
        label: "Contradictory",
        classes: "bg-rose-500/10 text-rose-600 dark:text-rose-400 border-rose-500/20",
        tooltip: "Multiple evidence items for this rule produce conflicting conclusions.",
      };
    default:
      return {
        label: "Unknown",
        classes: "bg-muted text-muted-foreground border-border",
        tooltip: "Evidence evaluation status is not available.",
      };
  }
}
```

---

## 4. Badge JSX

Inside the existing `assessment.detailed_findings.map((finding) => ...)` block, the
evidence citation sub-block already starts with:

```tsx
{/* Linked Evidence Citation */}
{finding.evidence && finding.evidence.length > 0 ? (
  <div className="border-t border-border/60 pt-2 space-y-1.5">
    <span className="font-mono text-[10px] uppercase text-muted-foreground">
      Supporting Evidence Citation:
    </span>
    ...
  </div>
) : (
  <div className="text-[10px] font-mono text-muted-foreground italic">
    No primary evidence citation attached to this rule.
  </div>
)}
```

The badge is inserted immediately **before** the existing label `"Supporting Evidence
Citation:"` (and before the fallback message for the empty case):

```tsx
{/* Evidence Evaluation Status Badge */}
{finding.evidence_status && (() => {
  const meta = evidenceStatusMeta(finding.evidence_status);
  return (
    <span
      title={meta.tooltip}
      className={`inline-flex items-center font-mono text-[9px] uppercase font-bold px-2 py-0.5 rounded-full border ${meta.classes}`}
    >
      {meta.label}
    </span>
  );
})()}
```

The badge is rendered regardless of whether evidence items are present, so users can
immediately see "No Evidence" on a mandatory rule at a glance.

---

## 5. Styling Rationale

- Uses existing Tailwind colour tokens already present in the file for eligibility badges.
- Font-mono + uppercase matches the other metadata badges in the same card (e.g., rule
  category, outcome status).
- `text-[9px]` keeps the badge compact; it sits on the same visual weight level as
  the `"Confidence: high"` annotation already shown per-evidence-item.

---

## 6. Test Strategy

1. **TypeScript compile check** (`tsc --noEmit`): confirms the helper parameter type
   `EvidenceEvaluationStatus | undefined` is handled exhaustively and that no new
   TypeScript errors are introduced.

2. **Next.js build** (`npm run build`): confirms the page compiles and the new JSX is
   valid React.

3. **Existing Playwright E2E**: the 10 journey tests in `journeys.spec.ts` continue to
   pass unmodified, verifying that the badge does not break any existing DOM selectors
   used by the test suite.

The badge is a purely additive DOM node. No existing selectors or test assertions target
the evidence citation sub-block by text content that would conflict with the new badge.
