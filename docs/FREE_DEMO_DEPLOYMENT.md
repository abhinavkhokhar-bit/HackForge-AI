# HackForge AI — Free Public Demo Deployment Guide (Cloudflare Pages)

This guide explains how to build and manually deploy **HackForge AI** as a zero-cost, zero-backend static public demo on **Cloudflare Pages** (Free plan).

---

## 1. Architecture Overview

When `NEXT_PUBLIC_DEMO_MODE=true` is set at build time:

- **Next.js Static Export (`output: "export"`):** Pre-renders all routes (including all curated `/opportunities/[id]` and `/execution-plans/[id]` routes via `generateStaticParams()`) into `apps/web/out/`.
- **Zero Backend / Zero Database / Zero Login:** All opportunity discovery, deterministic eligibility evaluation (180-day evidence freshness policy), explainable matching, deterministic strategy synthesis, saved opportunities, and execution workspace tracking run locally in the browser using `apps/web/src/lib/demo/`.
- **Browser-Local Persistence:** Profile edits, saved opportunities, assessments, matches, strategies, and execution plans are stored in `window.localStorage` under the `hackforge_demo_v1_*` namespace and can be cleared anytime via the **Reset Demo Data** button in the top demo banner.
- **Full-Stack Preservation:** Leaving `NEXT_PUBLIC_DEMO_MODE` unset or `false` preserves the complete Rust Axum + PostgreSQL 16 + Supabase JWT architecture unchanged.

---

## 2. Cloudflare Pages Configuration

1. In the **Cloudflare Dashboard**, go to **Workers & Pages** → **Create** → **Pages** → **Connect to Git** and select your GitHub repository.
2. Configure the build settings:
   - **Production branch:** `master` (or `main`)
   - **Framework preset:** `Next.js (Static HTML Export)` (or `None`)
   - **Build command:**
     ```bash
     npm ci && npm run build --workspace=apps/web
     ```
   - **Build output directory:**
     ```text
     apps/web/out
     ```
   - **Root directory:** `/` (repository root, because npm workspaces are defined in root `package.json`)
3. Add **Environment Variables** (Build-time):
   - `NEXT_PUBLIC_DEMO_MODE` = `true`
   - `NODE_VERSION` = `22` (recommended, matching `.github/workflows/ci.yml`)
   - *(No `DATABASE_URL`, `SUPABASE_JWT_SECRET`, `SUPABASE_SERVICE_ROLE_KEY`, or `GEMINI_API_KEY` is needed or should be added.)*

---

## 3. Testing the Static Output Locally

From the repository root or `apps/web`:

```powershell
cd apps/web
$env:NEXT_PUBLIC_DEMO_MODE="true"
npm run build
npx serve out -l 13001
```

Then open `http://127.0.0.1:13001` in a browser and verify:

- Top **Static Demo Mode** banner and **Reset Demo Data** control appear.
- `/opportunities/` lists the 9 curated demo opportunities (including `Kiroween 2026: The Frankenstein Challenge` and `[Sample Demo]` fixtures).
- Search, category filtering, and `/opportunities/kiroween-2026/` open and survive hard browser refresh (`F5`).
- Eligibility evaluation, evidence-status badges (`Verified Fresh`, `No Evidence`, `Stale Evidence`, `Low Confidence`, `Invalid Source`), matching, deterministic strategy, saving, and execution workspace task updates work with zero network calls to `/api/v1/`.

To run the automated Playwright static demo verification against `apps/web/out/`:

```powershell
# Serve apps/web/out on 127.0.0.1:13001, then:
$env:PLAYWRIGHT_BASE_URL="http://127.0.0.1:13001"
$env:DEMO_BASE_URL="http://127.0.0.1:13001"
npx playwright test e2e/demo.spec.ts --reporter=list
```

---

## 4. Known Limitations of the Static Demo

- **Curated Sample Dataset:** Displays the repository's seeded `Kiroween 2026` fixture plus clearly labeled `[Sample Demo]` opportunities rather than a live database.
- **Browser-Local Storage Only:** Changes are stored in the visitor's `localStorage` and are not synchronized across devices or browsers.
- **Deterministic Strategy Only:** Strategy generation runs deterministically in TypeScript without calling Gemini or exposing any API keys.
- **Pre-Rendered Dynamic Routes:** Only opportunity IDs/slugs and deterministic execution plan IDs (`demo-plan-<opportunity-id>`) in `apps/web/src/lib/demo/dataset.ts` are pre-rendered; unknown IDs render the static `404.html` page.
- **Admin/Curator Flows Excluded:** Admin opportunity publishing and authenticated backend mutations are intentionally excluded from static demo mode.
