"use client";

import { useEffect, useState, useTransition, useCallback } from "react";
import Link from "next/link";
import {
  fetchOpportunities,
  OpportunityCategory,
  OpportunityFormat,
  OpportunitySort,
  OpportunitySummary,
  saveOpportunity,
  removeSavedOpportunity,
} from "../../lib/api";

const CATEGORIES: { label: string; value: OpportunityCategory | "" }[] = [
  { label: "All Categories", value: "" },
  { label: "Hackathons", value: "hackathon" },
  { label: "Competitions", value: "competition" },
  { label: "Fellowships", value: "fellowship" },
  { label: "Grants", value: "grant" },
  { label: "Developer Programs", value: "developer_program" },
  { label: "Internships", value: "internship" },
  { label: "Other", value: "other" },
];

const FORMATS: { label: string; value: OpportunityFormat | "" }[] = [
  { label: "All Formats", value: "" },
  { label: "Online", value: "online" },
  { label: "In-Person", value: "in_person" },
  { label: "Hybrid", value: "hybrid" },
];

const SORTS: { label: string; value: OpportunitySort }[] = [
  { label: "Deadline (Soonest first)", value: "deadline_asc" },
  { label: "Deadline (Latest first)", value: "deadline_desc" },
  { label: "Prize Pool (Highest first)", value: "prize_desc" },
  { label: "Recently Published", value: "newest" },
  { label: "Featured", value: "featured" },
];

export default function OpportunitiesPage() {
  const [opportunities, setOpportunities] = useState<OpportunitySummary[]>([]);
  const [totalRecords, setTotalRecords] = useState<number>(0);
  const [totalPages, setTotalPages] = useState<number>(1);
  const [isLoading, setIsLoading] = useState<boolean>(true);
  const [error, setError] = useState<string | null>(null);

  // Filter and Query States
  const [search, setSearch] = useState<string>("");
  const [selectedCategory, setSelectedCategory] = useState<OpportunityCategory | "">("");
  const [selectedFormat, setSelectedFormat] = useState<OpportunityFormat | "">("");
  const [location, setLocation] = useState<string>("");
  const [remoteOnly, setRemoteOnly] = useState<boolean>(false);
  const [selectedSort, setSelectedSort] = useState<OpportunitySort>("deadline_asc");
  const [selectedTech, setSelectedTech] = useState<string>("");
  const [page, setPage] = useState<number>(1);

  const [, startTransition] = useTransition();

  const loadOpportunities = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    try {
      const res = await fetchOpportunities({
        q: search.trim() || undefined,
        category: selectedCategory || undefined,
        format: selectedFormat || undefined,
        location: location.trim() || undefined,
        remote: remoteOnly ? true : undefined,
        technology: selectedTech.trim() || undefined,
        sort: selectedSort,
        page,
        per_page: 12,
      });
      setOpportunities(res.data);
      setTotalRecords(res.pagination.total_records);
      setTotalPages(res.pagination.total_pages);
    } catch (err: unknown) {
      const message =
        err instanceof Error ? err.message : "Failed to load opportunities from catalog.";
      setError(message);
    } finally {
      setIsLoading(false);
    }
  }, [search, selectedCategory, selectedFormat, location, remoteOnly, selectedTech, selectedSort, page]);

  useEffect(() => {
    loadOpportunities();
  }, [loadOpportunities]);

  const handleClearFilters = () => {
    setSearch("");
    setSelectedCategory("");
    setSelectedFormat("");
    setLocation("");
    setRemoteOnly(false);
    setSelectedSort("deadline_asc");
    setSelectedTech("");
    setPage(1);
  };

  const handleToggleSave = async (opp: OpportunitySummary) => {
    startTransition(async () => {
      try {
        if (opp.is_saved) {
          await removeSavedOpportunity(opp.id);
          setOpportunities((prev) =>
            prev.map((item) => (item.id === opp.id ? { ...item, is_saved: false } : item))
          );
        } else {
          await saveOpportunity(opp.id);
          setOpportunities((prev) =>
            prev.map((item) => (item.id === opp.id ? { ...item, is_saved: true } : item))
          );
        }
      } catch (err: unknown) {
        // Handle unauthenticated user state gracefully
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
        month: "short",
        day: "numeric",
        year: "numeric",
      });
    } catch {
      return isoStr;
    }
  };

  const isFilterActive =
    search !== "" ||
    selectedCategory !== "" ||
    selectedFormat !== "" ||
    location !== "" ||
    remoteOnly ||
    selectedTech !== "";

  return (
    <div className="space-y-8">
      {/* Header Banner */}
      <section className="space-y-3">
        <div className="inline-flex items-center gap-2 px-3 py-1 text-xs font-mono rounded-full border border-border bg-muted/60 text-muted-foreground">
          <span className="w-2 h-2 rounded-full bg-emerald-500"></span>
          Evidence-Backed Opportunities
        </div>
        <h1 className="text-3xl sm:text-4xl font-bold tracking-tight text-foreground">
          Opportunity Intelligence Catalog
        </h1>
        <p className="text-muted-foreground text-sm sm:text-base max-w-3xl leading-relaxed">
          Every competition, hackathon, and grant listed here is supported by official source records
          and atomic eligibility evidence. Discover curated opportunities with traceable requirements.
        </p>
      </section>

      {/* Search and Filters Controls */}
      <section className="p-5 rounded-xl border border-border bg-card/40 space-y-4">
        <div className="grid grid-cols-1 sm:grid-cols-12 gap-3">
          {/* Search text input */}
          <div className="sm:col-span-4 relative">
            <input
              type="text"
              value={search}
              onChange={(e) => {
                setSearch(e.target.value);
                setPage(1);
              }}
              placeholder="Search by title, organizer, keywords..."
              className="w-full px-3.5 py-2 text-sm rounded-lg border border-border bg-background focus:outline-none focus:ring-1 focus:ring-foreground placeholder:text-muted-foreground/70"
            />
            {search && (
              <button
                onClick={() => setSearch("")}
                className="absolute right-3 top-2.5 text-xs text-muted-foreground hover:text-foreground"
                aria-label="Clear search"
              >
                &times;
              </button>
            )}
          </div>

          {/* Location input */}
          <div className="sm:col-span-3 relative">
            <input
              type="text"
              value={location}
              onChange={(e) => {
                setLocation(e.target.value);
                setPage(1);
              }}
              placeholder="Location (city or country)..."
              className="w-full px-3.5 py-2 text-sm rounded-lg border border-border bg-background focus:outline-none focus:ring-1 focus:ring-foreground placeholder:text-muted-foreground/70"
            />
            {location && (
              <button
                onClick={() => setLocation("")}
                className="absolute right-3 top-2.5 text-xs text-muted-foreground hover:text-foreground"
                aria-label="Clear location"
              >
                &times;
              </button>
            )}
          </div>

          {/* Format dropdown */}
          <div className="sm:col-span-2">
            <select
              value={selectedFormat}
              onChange={(e) => {
                setSelectedFormat(e.target.value as OpportunityFormat | "");
                setPage(1);
              }}
              className="w-full px-3 py-2 text-sm rounded-lg border border-border bg-background focus:outline-none focus:ring-1 focus:ring-foreground text-foreground"
            >
              {FORMATS.map((fmt) => (
                <option key={fmt.value} value={fmt.value}>
                  {fmt.label}
                </option>
              ))}
            </select>
          </div>

          {/* Sort dropdown */}
          <div className="sm:col-span-3">
            <select
              value={selectedSort}
              onChange={(e) => {
                setSelectedSort(e.target.value as OpportunitySort);
                setPage(1);
              }}
              className="w-full px-3 py-2 text-sm rounded-lg border border-border bg-background focus:outline-none focus:ring-1 focus:ring-foreground text-foreground"
            >
              {SORTS.map((s) => (
                <option key={s.value} value={s.value}>
                  {s.label}
                </option>
              ))}
            </select>
          </div>
        </div>

        {/* Category Filter Pills and Remote Toggle */}
        <div className="flex flex-wrap items-center justify-between gap-2 pt-1">
          <div className="flex flex-wrap items-center gap-1.5">
            <span className="text-xs font-mono text-muted-foreground mr-1">Category:</span>
            {CATEGORIES.map((cat) => {
              const isSelected = selectedCategory === cat.value;
              return (
                <button
                  key={cat.label}
                  onClick={() => {
                    setSelectedCategory(cat.value);
                    setPage(1);
                  }}
                  className={`px-2.5 py-1 text-xs rounded-full transition-colors border ${
                    isSelected
                      ? "bg-foreground text-background border-foreground font-medium"
                      : "bg-muted/50 text-muted-foreground border-border hover:bg-muted hover:text-foreground"
                  }`}
                >
                  {cat.label}
                </button>
              );
            })}
          </div>

          <label className="flex items-center gap-2 text-xs font-mono text-muted-foreground cursor-pointer select-none">
            <input
              type="checkbox"
              checked={remoteOnly}
              onChange={(e) => {
                setRemoteOnly(e.target.checked);
                setPage(1);
              }}
              className="rounded border-border text-foreground focus:ring-foreground"
            />
            Remote eligible only
          </label>
        </div>

        {/* Clear Filters Bar */}
        {isFilterActive && (
          <div className="pt-2 flex items-center justify-between border-t border-border/60 text-xs">
            <span className="text-muted-foreground">
              Showing filtered results ({totalRecords} found)
            </span>
            <button
              onClick={handleClearFilters}
              className="font-medium text-foreground hover:underline"
            >
              Reset all filters
            </button>
          </div>
        )}
      </section>

      {/* Main Content Area */}
      {isLoading ? (
        /* Loading Skeletons */
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
          {[1, 2, 3, 4, 5, 6].map((i) => (
            <div
              key={i}
              className="p-5 rounded-xl border border-border bg-card/30 space-y-4 animate-pulse"
            >
              <div className="h-4 bg-muted rounded w-2/3"></div>
              <div className="h-3 bg-muted rounded w-1/3"></div>
              <div className="space-y-2 pt-2">
                <div className="h-3 bg-muted rounded w-full"></div>
                <div className="h-3 bg-muted rounded w-5/6"></div>
              </div>
              <div className="h-6 bg-muted rounded-full w-1/2 pt-4"></div>
            </div>
          ))}
        </div>
      ) : error ? (
        /* Error State */
        <div className="p-8 rounded-xl border border-rose-500/30 bg-rose-500/5 text-center space-y-3">
          <p className="text-sm font-semibold text-rose-600 dark:text-rose-400">
            Catalog Error
          </p>
          <p className="text-xs text-muted-foreground max-w-md mx-auto">{error}</p>
          <button
            onClick={() => loadOpportunities()}
            className="px-4 py-1.5 text-xs font-medium rounded-lg border border-border bg-background hover:bg-muted transition-colors text-foreground"
          >
            Retry Connection
          </button>
        </div>
      ) : opportunities.length === 0 ? (
        /* Empty State */
        <div className="p-12 rounded-xl border border-dashed border-border text-center space-y-4">
          <div className="w-10 h-10 rounded-full bg-muted flex items-center justify-center mx-auto text-muted-foreground text-sm font-mono">
            0
          </div>
          <div className="space-y-1">
            <p className="text-base font-medium text-foreground">No matching opportunities</p>
            <p className="text-xs text-muted-foreground max-w-sm mx-auto">
              No curated opportunities match your active filters. Try broadening your keywords or resetting filters.
            </p>
          </div>
          {isFilterActive && (
            <button
              onClick={handleClearFilters}
              className="px-4 py-2 text-xs font-medium rounded-lg bg-foreground text-background hover:opacity-90 transition-opacity"
            >
              Clear All Filters
            </button>
          )}
        </div>
      ) : (
        /* Opportunity Cards Grid */
        <div className="space-y-6">
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
            {opportunities.map((opp) => {
              const prizeText = formatUsd(opp.total_prize_pool_usd);
              return (
                <div
                  key={opp.id}
                  className="group relative flex flex-col justify-between p-5 rounded-xl border border-border bg-card/60 hover:border-foreground/30 hover:shadow-sm transition-all"
                >
                  <div className="space-y-3">
                    {/* Header meta */}
                    <div className="flex items-start justify-between gap-2">
                      <div className="flex flex-wrap gap-1.5 items-center">
                        <span className="text-[10px] font-mono uppercase px-2 py-0.5 rounded border border-border bg-muted/70 text-foreground font-medium">
                          {opp.category.replace("_", " ")}
                        </span>
                        <span className="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-muted/40 text-muted-foreground">
                          {opp.format.replace("_", " ")}
                        </span>
                      </div>

                      {/* Bookmark button */}
                      <button
                        onClick={(e) => {
                          e.preventDefault();
                          handleToggleSave(opp);
                        }}
                        aria-label={opp.is_saved ? "Remove bookmark" : "Save opportunity"}
                        className={`p-1.5 rounded-lg border text-xs transition-colors ${
                          opp.is_saved
                            ? "bg-foreground text-background border-foreground"
                            : "border-border bg-background text-muted-foreground hover:text-foreground"
                        }`}
                      >
                        {opp.is_saved ? "★ Saved" : "☆ Save"}
                      </button>
                    </div>

                    {/* Title */}
                    <div>
                      <Link
                        href={`/opportunities/${opp.slug || opp.id}`}
                        className="text-base font-semibold tracking-tight text-foreground hover:underline line-clamp-2"
                      >
                        {opp.title}
                      </Link>
                      <p className="text-xs text-muted-foreground mt-0.5 font-medium">
                        {opp.organization_name}
                      </p>
                    </div>

                    {/* Description */}
                    <p className="text-xs text-muted-foreground line-clamp-3 leading-relaxed">
                      {opp.short_description}
                    </p>

                    {/* Technologies */}
                    {opp.technologies && opp.technologies.length > 0 && (
                      <div className="flex flex-wrap gap-1 pt-1">
                        {opp.technologies.slice(0, 4).map((tech) => (
                          <span
                            key={tech}
                            className="text-[10px] px-1.5 py-0.5 rounded bg-muted/40 text-muted-foreground border border-border/40 font-mono"
                          >
                            {tech}
                          </span>
                        ))}
                        {opp.technologies.length > 4 && (
                          <span className="text-[10px] px-1 text-muted-foreground font-mono">
                            +{opp.technologies.length - 4}
                          </span>
                        )}
                      </div>
                    )}
                  </div>

                  {/* Card Footer */}
                  <div className="pt-4 mt-4 border-t border-border/60 flex items-center justify-between text-xs">
                    <div>
                      <div className="text-[10px] font-mono text-muted-foreground uppercase">
                        Deadline
                      </div>
                      <div className="font-medium text-foreground">
                        {formatDate(opp.submission_deadline_at)}
                      </div>
                    </div>

                    {prizeText && (
                      <div className="text-right">
                        <div className="text-[10px] font-mono text-muted-foreground uppercase">
                          Prize Pool
                        </div>
                        <div className="font-semibold text-emerald-600 dark:text-emerald-400">
                          {prizeText}
                        </div>
                      </div>
                    )}
                  </div>

                  {/* Verification Pill */}
                  {opp.verified_at && (
                    <div className="mt-3 pt-2 border-t border-border/40 flex items-center gap-1.5 text-[10px] text-muted-foreground">
                      <span className="w-1.5 h-1.5 rounded-full bg-emerald-500"></span>
                      <span>Verified source documentation</span>
                    </div>
                  )}
                </div>
              );
            })}
          </div>

          {/* Pagination Controls */}
          {totalPages > 1 && (
            <div className="flex items-center justify-between border-t border-border pt-4 text-xs text-muted-foreground">
              <span>
                Page {page} of {totalPages} ({totalRecords} opportunities)
              </span>
              <div className="flex items-center gap-2">
                <button
                  disabled={page <= 1}
                  onClick={() => setPage((p) => Math.max(1, p - 1))}
                  className="px-3 py-1.5 rounded border border-border bg-background disabled:opacity-40 hover:bg-muted transition-colors text-foreground font-medium"
                >
                  Previous
                </button>
                <button
                  disabled={page >= totalPages}
                  onClick={() => setPage((p) => Math.min(totalPages, p + 1))}
                  className="px-3 py-1.5 rounded border border-border bg-background disabled:opacity-40 hover:bg-muted transition-colors text-foreground font-medium"
                >
                  Next
                </button>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
