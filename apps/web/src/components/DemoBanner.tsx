"use client";

import { useState } from "react";
import { isDemoMode, resetAllDemoData } from "@/lib/demo/config";

export function DemoBanner() {
  const [confirming, setConfirming] = useState(false);

  if (!isDemoMode()) {
    return null;
  }

  const handleReset = () => {
    resetAllDemoData();
    setConfirming(false);
    window.location.reload();
  };

  return (
    <div
      role="region"
      aria-label="Public Demo Mode Notice"
      className="border-b border-amber-500/30 bg-amber-500/10 text-amber-950 dark:text-amber-100 text-xs"
    >
      <div className="max-w-6xl mx-auto px-4 sm:px-6 py-2 flex flex-col sm:flex-row sm:items-center justify-between gap-2">
        <div className="flex items-start sm:items-center gap-2">
          <span className="inline-flex shrink-0 items-center px-2 py-0.5 rounded-full font-mono text-[10px] font-bold uppercase bg-amber-500/20 text-amber-800 dark:text-amber-200 border border-amber-500/30">
            Static Demo Mode
          </span>
          <p className="leading-snug">
            Curated sample &amp; repository-fixture data running locally without a backend or login.
            Profile, saved items, and execution progress are stored in this browser only.
          </p>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          {!confirming ? (
            <button
              type="button"
              onClick={() => setConfirming(true)}
              className="px-2.5 py-1 rounded-md border border-amber-500/40 bg-background/80 hover:bg-background text-foreground font-medium transition-colors"
            >
              Reset Demo Data
            </button>
          ) : (
            <div className="flex items-center gap-1.5">
              <span className="font-medium text-[11px]">Clear local data?</span>
              <button
                type="button"
                onClick={handleReset}
                className="px-2 py-1 rounded-md bg-rose-600 text-white hover:bg-rose-700 font-semibold transition-colors"
              >
                Confirm Reset
              </button>
              <button
                type="button"
                onClick={() => setConfirming(false)}
                className="px-2 py-1 rounded-md border border-border bg-background hover:bg-muted text-foreground transition-colors"
              >
                Cancel
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
