"use client";

import { useEffect, useState, useTransition, use } from "react";
import Link from "next/link";
import {
  fetchOpportunityDetail,
  OpportunityDetail,
  saveOpportunity,
  removeSavedOpportunity,
} from "../../../lib/api";

export default function OpportunityDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const resolvedParams = use(params);
  const idOrSlug = resolvedParams.id;

  const [detail, setDetail] = useState<OpportunityDetail | null>(null);
  const [isLoading, setIsLoading] = useState<boolean>(true);
  const [error, setError] = useState<string | null>(null);
  const [, startTransition] = useTransition();

  useEffect(() => {
    let isMounted = true;
    setIsLoading(true);
    setError(null);

    fetchOpportunityDetail(idOrSlug)
      .then((data) => {
        if (isMounted) setDetail(data);
      })
      .catch((err: unknown) => {
        if (isMounted) {
          const msg =
            err instanceof Error ? err.message : "Failed to load opportunity details.";
          setError(msg);
        }
      })
      .finally(() => {
        if (isMounted) setIsLoading(false);
      });

    return () => {
      isMounted = false;
    };
  }, [idOrSlug]);

  const handleToggleSave = async () => {
    if (!detail) return;
    startTransition(async () => {
      try {
        if (detail.is_saved) {
          await removeSavedOpportunity(detail.id);
          setDetail((prev) => (prev ? { ...prev, is_saved: false } : prev));
        } else {
          await saveOpportunity(detail.id);
          setDetail((prev) => (prev ? { ...prev, is_saved: true } : prev));
        }
      } catch (err: unknown) {
        const msg = err instanceof Error ? err.message : "Failed to update saved status";
        alert(`Authentication required: ${msg}`);
      }
    });
  };

  const formatUsd = (amount: number) => {
    if (amount <= 0) return null;
    return new Intl.NumberFormat("en-US", {
      style: "currency",
      currency: "USD",
      maximumFractionDigits: 0,
    }).format(amount);
  };

  const formatDate = (isoStr: string) => {
    try {
      const date = new Date(isoStr);
      return date.toLocaleDateString("en-US", {
        weekday: "short",
        month: "short",
        day: "numeric",
        year: "numeric",
      });
    } catch {
      return isoStr;
    }
  };

  if (isLoading) {
    return (
      <div className="space-y-6 max-w-4xl animate-pulse">
        <div className="h-4 bg-muted rounded w-32"></div>
        <div className="h-8 bg-muted rounded w-2/3"></div>
        <div className="h-4 bg-muted rounded w-1/3"></div>
        <div className="space-y-2 pt-6">
          <div className="h-4 bg-muted rounded w-full"></div>
          <div className="h-4 bg-muted rounded w-5/6"></div>
          <div className="h-4 bg-muted rounded w-4/6"></div>
        </div>
      </div>
    );
  }

  if (error || !detail) {
    return (
      <div className="p-8 rounded-xl border border-rose-500/30 bg-rose-500/5 text-center space-y-4 max-w-xl mx-auto">
        <p className="text-sm font-semibold text-rose-600 dark:text-rose-400">
          Opportunity Unavailable
        </p>
        <p className="text-xs text-muted-foreground">{error || "Record not found."}</p>
        <div>
          <Link
            href="/opportunities"
            className="inline-flex px-4 py-2 text-xs font-medium rounded-lg bg-foreground text-background hover:opacity-90 transition-opacity"
          >
            &larr; Back to Catalog
          </Link>
        </div>
      </div>
    );
  }

  const prizeFormatted = formatUsd(detail.total_prize_pool_usd);

  return (
    <div className="space-y-10 max-w-4xl">
      {/* Navigation Breadcrumb */}
      <div>
        <Link
          href="/opportunities"
          className="inline-flex items-center gap-1.5 text-xs text-muted-foreground hover:text-foreground transition-colors"
        >
          &larr; Back to Opportunities
        </Link>
      </div>

      {/* Main Header Card */}
      <section className="p-6 sm:p-8 rounded-2xl border border-border bg-card/60 space-y-6">
        <div className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex flex-wrap items-center gap-2">
              <span className="text-xs font-mono uppercase px-2.5 py-0.5 rounded-full border border-border bg-muted font-medium text-foreground">
                {detail.category.replace("_", " ")}
              </span>
              <span className="text-xs font-mono uppercase px-2.5 py-0.5 rounded-full bg-muted/60 text-muted-foreground">
                {detail.format.replace("_", " ")}
              </span>
              {detail.verified_at && (
                <span className="inline-flex items-center gap-1.5 text-xs font-mono px-2.5 py-0.5 rounded-full bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20">
                  <span className="w-1.5 h-1.5 rounded-full bg-emerald-500"></span>
                  Verified {formatDate(detail.verified_at)}
                </span>
              )}
            </div>

            {/* Save / Bookmark Button */}
            <button
              onClick={handleToggleSave}
              className={`px-3.5 py-1.5 text-xs font-medium rounded-lg border transition-colors flex items-center gap-1.5 ${
                detail.is_saved
                  ? "bg-foreground text-background border-foreground shadow-sm"
                  : "border-border bg-background text-foreground hover:bg-muted"
              }`}
            >
              <span>{detail.is_saved ? "★" : "☆"}</span>
              <span>{detail.is_saved ? "Saved in Workspace" : "Save Opportunity"}</span>
            </button>
          </div>

          <h1 className="text-2xl sm:text-4xl font-bold tracking-tight text-foreground">
            {detail.title}
          </h1>

          <p className="text-sm font-medium text-muted-foreground">
            Organized by <span className="text-foreground">{detail.organization_name}</span>
            {detail.location_city && ` • ${detail.location_city}`}
            {detail.location_country_code && `, ${detail.location_country_code}`}
          </p>
        </div>

        {/* Short Summary Lead */}
        <p className="text-base text-foreground/90 leading-relaxed font-normal border-l-2 border-foreground/20 pl-4">
          {detail.short_description}
        </p>

        {/* Key Attributes Grid */}
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-4 pt-4 border-t border-border/70 text-xs">
          <div>
            <span className="font-mono text-muted-foreground uppercase text-[10px]">
              Submission Deadline
            </span>
            <p className="font-semibold text-foreground text-sm mt-0.5">
              {formatDate(detail.submission_deadline_at)}
            </p>
          </div>

          <div>
            <span className="font-mono text-muted-foreground uppercase text-[10px]">
              Event Dates
            </span>
            <p className="font-semibold text-foreground text-sm mt-0.5">
              {formatDate(detail.event_start_at)}
            </p>
          </div>

          {prizeFormatted && (
            <div>
              <span className="font-mono text-muted-foreground uppercase text-[10px]">
                Total Prize Pool
              </span>
              <p className="font-semibold text-emerald-600 dark:text-emerald-400 text-sm mt-0.5">
                {prizeFormatted}
              </p>
            </div>
          )}

          <div>
            <span className="font-mono text-muted-foreground uppercase text-[10px]">
              Confidence Score
            </span>
            <p className="font-semibold text-foreground text-sm mt-0.5">
              {(detail.confidence_score * 100).toFixed(0)}% Documented
            </p>
          </div>
        </div>

        {/* Official Action Links */}
        <div className="flex flex-wrap items-center gap-3 pt-2">
          {detail.application_url && (
            <a
              href={detail.application_url}
              target="_blank"
              rel="noopener noreferrer"
              className="px-4 py-2 text-xs font-semibold rounded-lg bg-foreground text-background hover:opacity-90 transition-opacity flex items-center gap-1.5"
            >
              <span>Apply on Official Portal</span>
              <span>&nearr;</span>
            </a>
          )}
          {detail.website_url && (
            <a
              href={detail.website_url}
              target="_blank"
              rel="noopener noreferrer"
              className="px-4 py-2 text-xs font-medium rounded-lg border border-border bg-background hover:bg-muted transition-colors text-foreground flex items-center gap-1.5"
            >
              <span>Official Website</span>
              <span>&nearr;</span>
            </a>
          )}
        </div>
      </section>

      {/* Full Description Section */}
      <section className="space-y-4">
        <h2 className="text-lg font-bold tracking-tight text-foreground font-mono uppercase text-xs">
          Overview & Challenge Scope
        </h2>
        <div className="p-6 rounded-xl border border-border bg-card/30 prose dark:prose-invert max-w-none text-sm text-foreground/90 leading-relaxed whitespace-pre-line">
          {detail.full_description}
        </div>
      </section>

      {/* Technologies & Tracks */}
      {detail.technologies && detail.technologies.length > 0 && (
        <section className="space-y-3">
          <h2 className="text-lg font-bold tracking-tight text-foreground font-mono uppercase text-xs">
            Relevant Technologies & Stacks
          </h2>
          <div className="flex flex-wrap gap-2">
            {detail.technologies.map((t) => (
              <span
                key={t}
                className="px-3 py-1 rounded-lg border border-border bg-muted/60 text-xs font-mono text-foreground font-medium"
              >
                {t}
              </span>
            ))}
          </div>
        </section>
      )}

      {/* Verified Requirement Evidence Section */}
      <section className="space-y-4">
        <div className="space-y-1">
          <h2 className="text-lg font-bold tracking-tight text-foreground font-mono uppercase text-xs">
            Verified Requirement Evidence
          </h2>
          <p className="text-xs text-muted-foreground">
            Verbatim quotes extracted from canonical sources substantiate all stated rules and requirements.
          </p>
        </div>

        {detail.evidence && detail.evidence.length > 0 ? (
          <div className="space-y-3">
            {detail.evidence.map((ev) => (
              <div
                key={ev.id}
                className="p-4 rounded-xl border border-border bg-card/40 space-y-2 text-xs"
              >
                <div className="flex items-center justify-between text-muted-foreground">
                  <span className="font-mono text-[10px] uppercase font-semibold text-foreground">
                    {ev.section_reference || "Official Requirement Citation"}
                  </span>
                  <span className="font-mono text-[10px] px-2 py-0.5 rounded-full bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20">
                    Confidence: {ev.confidence_level}
                  </span>
                </div>
                <blockquote className="border-l-2 border-foreground/30 pl-3 italic text-foreground text-xs leading-relaxed">
                  &ldquo;{ev.verbatim_text}&rdquo;
                </blockquote>
                <div className="text-[10px] text-muted-foreground font-mono pt-1">
                  Verified: {formatDate(ev.verified_at)}
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="p-6 rounded-xl border border-dashed border-border text-center text-xs text-muted-foreground">
            No atomic evidence excerpts recorded yet. Full official rules available in verified sources below.
          </div>
        )}
      </section>

      {/* Official Sources Section */}
      <section className="space-y-4">
        <div className="space-y-1">
          <h2 className="text-lg font-bold tracking-tight text-foreground font-mono uppercase text-xs">
            Canonical Documentation Sources
          </h2>
          <p className="text-xs text-muted-foreground">
            Traceable primary source URLs cited by curators for this opportunity.
          </p>
        </div>

        {detail.sources && detail.sources.length > 0 ? (
          <div className="space-y-2.5">
            {detail.sources.map((src) => (
              <div
                key={src.id}
                className="p-4 rounded-xl border border-border bg-card/40 flex flex-col sm:flex-row sm:items-center justify-between gap-3 text-xs"
              >
                <div className="space-y-1">
                  <div className="flex items-center gap-2">
                    <span className="font-mono text-[10px] uppercase px-1.5 py-0.5 rounded bg-muted text-foreground">
                      {src.source_type.replace("_", " ")}
                    </span>
                    <span className="font-medium text-foreground">{src.source_title}</span>
                  </div>
                  {src.source_publisher && (
                    <p className="text-[11px] text-muted-foreground">
                      Publisher: {src.source_publisher}
                    </p>
                  )}
                  {src.notes && (
                    <p className="text-[11px] text-muted-foreground italic">{src.notes}</p>
                  )}
                </div>

                <div className="flex items-center gap-3">
                  <span className="text-[10px] font-mono text-muted-foreground">
                    Checked {formatDate(src.retrieved_at)}
                  </span>
                  <a
                    href={src.canonical_url}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="px-3 py-1.5 rounded-lg border border-border bg-background hover:bg-muted transition-colors text-foreground text-xs font-medium inline-flex items-center gap-1"
                  >
                    <span>View Source</span>
                    <span>&nearr;</span>
                  </a>
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="p-6 rounded-xl border border-dashed border-border text-center text-xs text-muted-foreground">
            No source documents cited.
          </div>
        )}
      </section>
    </div>
  );
}
