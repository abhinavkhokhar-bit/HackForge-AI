"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  fetchSavedOpportunities,
  removeSavedOpportunity,
  SavedOpportunityItem,
  ApiClientError,
} from "@/lib/api";

export default function SavedOpportunitiesPage() {
  const [savedItems, setSavedItems] = useState<SavedOpportunityItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [removingId, setRemovingId] = useState<string | null>(null);
  const [priorityFilter, setPriorityFilter] = useState<string>("all");

  const loadSaved = async () => {
    try {
      setLoading(true);
      setError(null);
      const data = await fetchSavedOpportunities();
      setSavedItems(data || []);
    } catch (err: unknown) {
      if (err instanceof ApiClientError) {
        setError(err.message);
      } else {
        setError(err instanceof Error ? err.message : "Failed to load saved opportunities.");
      }
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadSaved();
  }, []);

  const handleRemove = async (opportunityId: string) => {
    try {
      setRemovingId(opportunityId);
      await removeSavedOpportunity(opportunityId);
      setSavedItems((prev) => prev.filter((item) => item.opportunity_id !== opportunityId));
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to remove saved opportunity.");
    } finally {
      setRemovingId(null);
    }
  };

  const filteredItems = savedItems.filter((item) => {
    if (priorityFilter === "all") return true;
    return item.priority.toLowerCase() === priorityFilter.toLowerCase();
  });

  const formatUsd = (amount: number) => {
    return new Intl.NumberFormat("en-US", {
      style: "currency",
      currency: "USD",
      maximumFractionDigits: 0,
    }).format(amount);
  };

  const formatDate = (isoString: string) => {
    try {
      const date = new Date(isoString);
      return date.toLocaleDateString("en-US", {
        month: "short",
        day: "numeric",
        year: "numeric",
      });
    } catch {
      return isoString;
    }
  };

  const getPriorityBadgeClass = (priority: string) => {
    switch (priority.toLowerCase()) {
      case "high":
        return "bg-rose-500/10 text-rose-600 dark:text-rose-400 border-rose-500/20";
      case "medium":
        return "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20";
      case "low":
      default:
        return "bg-blue-500/10 text-blue-600 dark:text-blue-400 border-blue-500/20";
    }
  };

  return (
    <div className="space-y-8">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-border pb-6">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Saved Opportunities</h1>
          <p className="text-sm text-muted-foreground mt-1">
            Your shortlisted hackathons and grants. Run deterministic eligibility checks and generate tailored strategies.
          </p>
        </div>
        <div className="flex items-center gap-3">
          <Link
            href="/opportunities"
            className="inline-flex items-center justify-center text-xs font-semibold px-4 py-2 rounded-md bg-emerald-600 text-white hover:bg-emerald-700 transition-colors shadow-xs"
          >
            + Discover More Opportunities
          </Link>
        </div>
      </div>

      {/* Filter and Count Bar */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div className="text-sm text-muted-foreground">
          Showing <span className="font-semibold text-foreground">{filteredItems.length}</span>{" "}
          {filteredItems.length === 1 ? "saved opportunity" : "saved opportunities"}
        </div>
        <div className="flex items-center gap-2">
          <span className="text-xs text-muted-foreground font-medium">Filter by Priority:</span>
          <select
            value={priorityFilter}
            onChange={(e) => setPriorityFilter(e.target.value)}
            className="text-xs px-2.5 py-1.5 rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
          >
            <option value="all">All Priorities</option>
            <option value="high">High Priority</option>
            <option value="medium">Medium Priority</option>
            <option value="low">Low Priority</option>
          </select>
        </div>
      </div>

      {/* Error Alert */}
      {error && (
        <div className="p-4 rounded-lg bg-red-500/10 border border-red-500/20 text-red-600 dark:text-red-400 text-sm flex items-center justify-between">
          <span>{error}</span>
          <button
            type="button"
            onClick={loadSaved}
            className="text-xs font-semibold underline underline-offset-2 ml-4"
          >
            Retry
          </button>
        </div>
      )}

      {/* Loading Skeleton */}
      {loading && (
        <div className="space-y-4 animate-pulse">
          {[1, 2, 3].map((n) => (
            <div key={n} className="h-32 rounded-xl border border-border bg-card p-6"></div>
          ))}
        </div>
      )}

      {/* Empty State */}
      {!loading && filteredItems.length === 0 && (
        <div className="text-center py-16 px-4 rounded-2xl border border-dashed border-border bg-muted/20 space-y-4">
          <div className="w-12 h-12 rounded-full bg-muted flex items-center justify-center mx-auto text-muted-foreground">
            <svg
              className="w-6 h-6"
              fill="none"
              viewBox="0 0 24 24"
              strokeWidth="1.5"
              stroke="currentColor"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                d="M17.593 3.322c1.1.128 1.907 1.077 1.907 2.185V21L12 17.25 4.5 21V5.507c0-1.108.806-2.057 1.907-2.185a48.507 48.507 0 0111.186 0z"
              />
            </svg>
          </div>
          <h2 className="text-lg font-semibold">No saved opportunities</h2>
          <p className="text-sm text-muted-foreground max-w-md mx-auto">
            {priorityFilter !== "all"
              ? `You do not have any saved opportunities matching "${priorityFilter}" priority.`
              : "You have not bookmarked any hackathons or competitions yet. Discover verified events from our catalog to shortlist them."}
          </p>
          <div className="pt-2">
            <Link
              href="/opportunities"
              className="inline-flex items-center text-xs font-semibold px-4 py-2 rounded-md bg-emerald-600 text-white hover:bg-emerald-700 transition-colors shadow-xs"
            >
              Browse Opportunity Catalog &rarr;
            </Link>
          </div>
        </div>
      )}

      {/* Saved Items List */}
      {!loading && filteredItems.length > 0 && (
        <div className="space-y-4">
          {filteredItems.map((item) => {
            const opp = item.opportunity;
            const targetUrl = `/opportunities/${opp.slug || opp.id}`;
            const isRemoving = removingId === item.opportunity_id;

            return (
              <div
                key={item.id}
                className="p-6 rounded-xl border border-border bg-card shadow-xs hover:border-foreground/20 transition-all flex flex-col md:flex-row md:items-center justify-between gap-6"
              >
                {/* Left: Summary & Metadata */}
                <div className="space-y-3 flex-1 min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <span
                      className={`text-[11px] font-mono font-medium px-2 py-0.5 rounded-full border ${getPriorityBadgeClass(
                        item.priority
                      )}`}
                    >
                      Priority: {item.priority.toUpperCase()}
                    </span>
                    <span className="text-[11px] font-mono uppercase px-2 py-0.5 rounded-md border border-border bg-muted text-muted-foreground">
                      {opp.category}
                    </span>
                    <span className="text-[11px] font-mono uppercase px-2 py-0.5 rounded-md border border-border bg-muted text-muted-foreground">
                      {opp.format}
                    </span>
                  </div>

                  <div>
                    <Link
                      href={targetUrl}
                      className="text-lg font-bold tracking-tight hover:text-emerald-600 transition-colors"
                    >
                      {opp.title}
                    </Link>
                    <p className="text-xs text-muted-foreground mt-0.5">
                      by <span className="font-medium text-foreground">{opp.organization_name}</span>
                    </p>
                  </div>

                  <p className="text-xs text-muted-foreground line-clamp-2">
                    {opp.short_description}
                  </p>

                  {/* Notes if present */}
                  {item.notes && (
                    <div className="p-2.5 rounded-md bg-muted/40 border border-border/60 text-xs text-muted-foreground">
                      <strong className="text-foreground">Your Note:</strong> {item.notes}
                    </div>
                  )}

                  {/* Badges / Tech */}
                  {opp.technologies && opp.technologies.length > 0 && (
                    <div className="flex flex-wrap gap-1.5 pt-1">
                      {opp.technologies.slice(0, 5).map((t) => (
                        <span
                          key={t}
                          className="text-[10px] font-mono px-2 py-0.5 rounded bg-muted text-muted-foreground border border-border/50"
                        >
                          {t}
                        </span>
                      ))}
                      {opp.technologies.length > 5 && (
                        <span className="text-[10px] text-muted-foreground">
                          +{opp.technologies.length - 5} more
                        </span>
                      )}
                    </div>
                  )}
                </div>

                {/* Right: Metrics & Actions */}
                <div className="flex flex-col sm:flex-row md:flex-col items-start sm:items-center md:items-end justify-between sm:justify-end gap-4 border-t md:border-t-0 border-border pt-4 md:pt-0 shrink-0">
                  <div className="text-left md:text-right">
                    <div className="text-base font-bold text-foreground">
                      {formatUsd(opp.total_prize_pool_usd)}
                    </div>
                    <div className="text-[11px] text-muted-foreground">
                      Deadline:{" "}
                      <span className="font-medium text-foreground">
                        {formatDate(opp.submission_deadline_at)}
                      </span>
                    </div>
                  </div>

                  <div className="flex items-center gap-2 w-full sm:w-auto">
                    <button
                      type="button"
                      disabled={isRemoving}
                      onClick={() => handleRemove(item.opportunity_id)}
                      className="px-3 py-1.5 rounded-md text-xs font-medium border border-border hover:bg-muted text-muted-foreground hover:text-red-500 transition-colors"
                      title="Remove from saved list"
                    >
                      {isRemoving ? "Removing..." : "Remove"}
                    </button>
                    <Link
                      href={targetUrl}
                      className="px-3.5 py-1.5 rounded-md text-xs font-semibold bg-primary text-primary-foreground hover:opacity-90 transition-opacity"
                    >
                      View &amp; Evaluate &rarr;
                    </Link>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
