/**
 * Demo mode configuration and versioned browser-local storage keys.
 *
 * When NEXT_PUBLIC_DEMO_MODE=true, the frontend operates as a static,
 * zero-backend public demonstration without requiring authentication,
 * a Rust API server, or an external PostgreSQL database.
 */

export function isDemoMode(): boolean {
  return process.env.NEXT_PUBLIC_DEMO_MODE === "true";
}

export const DEMO_STORAGE_PREFIX = "hackforge_demo_v1";

export const DEMO_STORAGE_KEYS = {
  profile: `${DEMO_STORAGE_PREFIX}_profile`,
  saved: `${DEMO_STORAGE_PREFIX}_saved`,
  assessments: `${DEMO_STORAGE_PREFIX}_assessments`,
  matches: `${DEMO_STORAGE_PREFIX}_matches`,
  strategies: `${DEMO_STORAGE_PREFIX}_strategies`,
  plans: `${DEMO_STORAGE_PREFIX}_plans`,
} as const;

export const DEMO_USER_ID = "00000000-0000-4000-8000-00000000demo";

export function resetAllDemoData(): void {
  if (typeof window === "undefined") return;
  try {
    Object.values(DEMO_STORAGE_KEYS).forEach((key) => {
      window.localStorage.removeItem(key);
    });
  } catch {
    // Ignore storage access errors in restricted environments
  }
}
