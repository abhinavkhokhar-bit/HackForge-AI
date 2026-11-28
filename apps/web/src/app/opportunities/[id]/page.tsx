"use client";

import { useEffect, useState, useTransition, use } from "react";
import Link from "next/link";
import {
  fetchOpportunityDetail,
  OpportunityDetail,
  saveOpportunity,
  removeSavedOpportunity,
  fetchEligibilityAssessment,
  evaluateEligibilityAssessment,
  EligibilityAssessment,
  fetchOpportunityMatch,
  evaluateOpportunityMatch,
  OpportunityMatchScore,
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
  const [assessment, setAssessment] = useState<EligibilityAssessment | null>(null);
  const [isEvaluating, setIsEvaluating] = useState<boolean>(false);
  const [assessmentError, setAssessmentError] = useState<string | null>(null);
  const [matchScore, setMatchScore] = useState<OpportunityMatchScore | null>(null);
  const [isEvaluatingMatch, setIsEvaluatingMatch] = useState<boolean>(false);
  const [matchError, setMatchError] = useState<string | null>(null);
  const [, startTransition] = useTransition();

  useEffect(() => {
    let isMounted = true;
    setIsLoading(true);
    setError(null);

    fetchOpportunityDetail(idOrSlug)
      .then((data) => {
        if (isMounted) {
          setDetail(data);
          // Attempt to load existing assessment
          fetchEligibilityAssessment(data.id)
            .then((existing) => {
              if (isMounted && existing) setAssessment(existing);
            })
            .catch(() => {
              // Unauthenticated or not yet assessed; silent fallback
            });

          // Attempt to load existing match score
          fetchOpportunityMatch(data.id)
            .then((existingMatch) => {
              if (isMounted && existingMatch) setMatchScore(existingMatch);
            })
            .catch(() => {
              // Unauthenticated or not yet calculated; silent fallback
            });
        }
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

  const handleEvaluateEligibility = async () => {
    if (!detail) return;
    setIsEvaluating(true);
    setAssessmentError(null);

    try {
      const result = await evaluateEligibilityAssessment(detail.id);
      setAssessment(result);
    } catch (err: unknown) {
      const msg =
        err instanceof Error ? err.message : "Failed to evaluate eligibility";
      setAssessmentError(msg);
    } finally {
      setIsEvaluating(false);
    }
  };

  const handleEvaluateMatch = async () => {
    if (!detail) return;
    setIsEvaluatingMatch(true);
    setMatchError(null);

    try {
      const result = await evaluateOpportunityMatch(detail.id);
      setMatchScore(result);
    } catch (err: unknown) {
      const msg =
        err instanceof Error ? err.message : "Failed to calculate opportunity match";
      setMatchError(msg);
    } finally {
      setIsEvaluatingMatch(false);
    }
  };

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

      {/* Deterministic Eligibility Assessment Section */}
      <section className="space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div className="space-y-1">
            <h2 className="text-lg font-bold tracking-tight text-foreground font-mono uppercase text-xs">
              Deterministic Eligibility Assessment
            </h2>
            <p className="text-xs text-muted-foreground">
              Audit your competitor profile against verified organizer requirements with zero non-deterministic guessing.
            </p>
          </div>

          <button
            onClick={handleEvaluateEligibility}
            disabled={isEvaluating}
            className="px-4 py-2 text-xs font-semibold rounded-lg bg-foreground text-background hover:opacity-90 disabled:opacity-50 transition-all flex items-center justify-center gap-2 shadow-sm self-start sm:self-auto"
          >
            {isEvaluating ? (
              <>
                <span className="w-3 h-3 border-2 border-background border-t-transparent rounded-full animate-spin"></span>
                <span>Auditing Profile...</span>
              </>
            ) : (
              <>
                <span>⚡</span>
                <span>{assessment ? "Re-evaluate Eligibility" : "Evaluate My Eligibility"}</span>
              </>
            )}
          </button>
        </div>

        {assessmentError && (
          <div className="p-4 rounded-xl border border-rose-500/30 bg-rose-500/5 text-xs text-rose-600 dark:text-rose-400 space-y-1">
            <p className="font-semibold">Unable to Complete Evaluation</p>
            <p>{assessmentError}</p>
            {assessmentError.toLowerCase().includes("profile") && (
              <p className="pt-1">
                <Link href="/profile" className="underline font-semibold hover:text-foreground">
                  &rarr; Go to User Profile to configure your details
                </Link>
              </p>
            )}
          </div>
        )}

        {assessment ? (
          <div className="space-y-4">
            {/* Overall Status Banner */}
            <div
              className={`p-5 rounded-2xl border transition-all ${
                assessment.status === "ELIGIBLE"
                  ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-950 dark:text-emerald-100"
                  : assessment.status === "INELIGIBLE"
                  ? "border-rose-500/40 bg-rose-500/10 text-rose-950 dark:text-rose-100"
                  : "border-amber-500/40 bg-amber-500/10 text-amber-950 dark:text-amber-100"
              }`}
            >
              <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div className="space-y-1">
                  <div className="flex items-center gap-2">
                    <span
                      className={`font-mono text-xs font-bold px-2.5 py-0.5 rounded-full uppercase tracking-wider ${
                        assessment.status === "ELIGIBLE"
                          ? "bg-emerald-600 text-white"
                          : assessment.status === "INELIGIBLE"
                          ? "bg-rose-600 text-white"
                          : "bg-amber-600 text-white"
                      }`}
                    >
                      {assessment.status.replace("_", " ")}
                    </span>
                    <span className="text-[11px] font-mono text-muted-foreground">
                      Audited {formatDate(assessment.evaluated_at)}
                    </span>
                  </div>
                  <p className="text-sm font-semibold text-foreground pt-1">
                    {assessment.summary_reason}
                  </p>
                </div>
              </div>
            </div>

            {/* Individual Requirement Findings */}
            <div className="space-y-3">
              <h3 className="text-xs font-mono uppercase text-muted-foreground tracking-wider">
                Requirement Breakdown ({assessment.detailed_findings.length} Evaluated)
              </h3>

              {assessment.detailed_findings.map((finding) => (
                <div
                  key={finding.rule_id}
                  className="p-4 rounded-xl border border-border bg-card/40 space-y-3 text-xs"
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2">
                      <span className="font-mono text-[10px] uppercase px-2 py-0.5 rounded bg-muted text-foreground font-semibold">
                        {finding.rule_category.replace("_", " ")}
                      </span>
                      {finding.is_mandatory && (
                        <span className="font-mono text-[9px] uppercase px-1.5 py-0.5 rounded bg-rose-500/10 text-rose-600 border border-rose-500/20 font-medium">
                          Mandatory
                        </span>
                      )}
                    </div>

                    <span
                      className={`font-mono text-[10px] uppercase font-bold px-2 py-0.5 rounded-full border ${
                        finding.outcome === "SATISFIED"
                          ? "bg-emerald-500/15 text-emerald-600 dark:text-emerald-400 border-emerald-500/30"
                          : finding.outcome === "NOT_SATISFIED"
                          ? "bg-rose-500/15 text-rose-600 dark:text-rose-400 border-rose-500/30"
                          : finding.outcome === "UNKNOWN"
                          ? "bg-amber-500/15 text-amber-600 dark:text-amber-400 border-amber-500/30"
                          : "bg-purple-500/15 text-purple-600 dark:text-purple-400 border-purple-500/30"
                      }`}
                    >
                      {finding.outcome.replace("_", " ")}
                    </span>
                  </div>

                  <div>
                    <p className="font-semibold text-foreground text-sm">{finding.description}</p>
                    <p className="text-muted-foreground mt-1 leading-relaxed">{finding.reason}</p>
                  </div>

                  {/* Missing Profile Fields Alert */}
                  {finding.missing_fields && finding.missing_fields.length > 0 && (
                    <div className="p-2.5 rounded-lg border border-amber-500/30 bg-amber-500/10 text-amber-900 dark:text-amber-200 flex items-center justify-between text-[11px]">
                      <span>
                        Missing from profile:{" "}
                        <strong className="font-mono">
                          {finding.missing_fields.join(", ")}
                        </strong>
                      </span>
                      <Link href="/profile" className="underline font-semibold hover:text-foreground">
                        Update Profile &rarr;
                      </Link>
                    </div>
                  )}

                  {/* Linked Evidence Citation */}
                  {finding.evidence && finding.evidence.length > 0 ? (
                    <div className="border-t border-border/60 pt-2 space-y-1.5">
                      <span className="font-mono text-[10px] uppercase text-muted-foreground">
                        Supporting Evidence Citation:
                      </span>
                      {finding.evidence.map((ev) => (
                        <div key={ev.evidence_id} className="border-l-2 border-foreground/30 pl-3 space-y-1">
                          <blockquote className="italic text-foreground text-[11px]">
                            &ldquo;{ev.verbatim_text}&rdquo;
                          </blockquote>
                          <div className="flex items-center gap-2 text-[10px] text-muted-foreground font-mono">
                            {ev.section_reference && <span>Section: {ev.section_reference}</span>}
                            <span>•</span>
                            <span>Confidence: {ev.confidence_level}</span>
                            {ev.source_url && (
                              <>
                                <span>•</span>
                                <a
                                  href={ev.source_url}
                                  target="_blank"
                                  rel="noopener noreferrer"
                                  className="underline text-foreground"
                                >
                                  Source Link &nearr;
                                </a>
                              </>
                            )}
                          </div>
                        </div>
                      ))}
                    </div>
                  ) : (
                    <div className="text-[10px] font-mono text-muted-foreground italic">
                      No primary evidence citation attached to this rule.
                    </div>
                  )}
                </div>
              ))}
            </div>

            {/* Informational Disclaimer */}
            <p className="text-[11px] text-muted-foreground italic border-t border-border/60 pt-3">
              Disclaimer: Eligibility assessments are calculated deterministically by HackForge AI using public rules and competitor profile data. Final acceptance is determined exclusively by the opportunity organizer.
            </p>
          </div>
        ) : (
          <div className="p-6 rounded-xl border border-dashed border-border text-center space-y-2">
            <p className="text-xs font-medium text-foreground">
              No eligibility audit run yet for your profile.
            </p>
            <p className="text-[11px] text-muted-foreground max-w-md mx-auto">
              Click &ldquo;Evaluate My Eligibility&rdquo; above to cross-reference your profile attributes against verified organizer requirements.
            </p>
          </div>
        )}
      </section>

      {/* Explainable Opportunity Matching Engine Section */}
      <section className="space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div className="space-y-1">
            <h2 className="text-lg font-bold tracking-tight text-foreground font-mono uppercase text-xs">
              Explainable Opportunity Compatibility Fit
            </h2>
            <p className="text-xs text-muted-foreground">
              Deterministic compatibility evaluation across verified skills, technology stack, experience level, and available time.
            </p>
          </div>

          <button
            onClick={handleEvaluateMatch}
            disabled={isEvaluatingMatch}
            className="px-4 py-2 text-xs font-semibold rounded-lg bg-foreground text-background hover:opacity-90 disabled:opacity-50 transition-all flex items-center justify-center gap-2 shadow-sm self-start sm:self-auto"
          >
            {isEvaluatingMatch ? (
              <>
                <span className="w-3 h-3 border-2 border-background border-t-transparent rounded-full animate-spin"></span>
                <span>Calculating Fit...</span>
              </>
            ) : (
              <>
                <span>🎯</span>
                <span>{matchScore ? "Re-calculate Fit Score" : "Calculate Opportunity Fit"}</span>
              </>
            )}
          </button>
        </div>

        {matchError && (
          <div className="p-4 rounded-xl border border-rose-500/30 bg-rose-500/5 text-xs text-rose-600 dark:text-rose-400 space-y-1">
            <p className="font-semibold">Unable to Calculate Fit</p>
            <p>{matchError}</p>
            {matchError.toLowerCase().includes("profile") && (
              <p className="pt-1">
                <Link href="/profile" className="underline font-semibold hover:text-foreground">
                  &rarr; Configure User Profile to enable match scoring
                </Link>
              </p>
            )}
          </div>
        )}

        {matchScore ? (
          <div className="space-y-4">
            {/* Match Header Banner */}
            <div className="p-5 rounded-2xl border border-border bg-card/60 space-y-4">
              <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                <div className="space-y-1">
                  <div className="flex items-center gap-2">
                    <span className="text-3xl font-extrabold tracking-tight font-mono text-foreground">
                      {matchScore.overall_score}
                      <span className="text-sm font-normal text-muted-foreground">/100</span>
                    </span>
                    <span
                      className={`text-xs font-mono font-bold px-2.5 py-0.5 rounded-full uppercase tracking-wider ${
                        matchScore.confidence === "HIGH"
                          ? "bg-emerald-500/20 text-emerald-600 dark:text-emerald-400 border border-emerald-500/30"
                          : matchScore.confidence === "MEDIUM"
                          ? "bg-amber-500/20 text-amber-600 dark:text-amber-400 border border-amber-500/30"
                          : "bg-rose-500/20 text-rose-600 dark:text-rose-400 border border-rose-500/30"
                      }`}
                    >
                      {matchScore.confidence} Confidence ({matchScore.coverage_percentage}% Data Coverage)
                    </span>
                  </div>

                  <p className="text-xs font-medium text-foreground/90 pt-1 leading-relaxed">
                    {matchScore.action_recommendation}
                  </p>
                </div>

                <div className="text-right sm:text-right text-[11px] font-mono text-muted-foreground">
                  <div>Engine v{matchScore.algorithm_version}</div>
                  <div>Calculated {formatDate(matchScore.calculated_at)}</div>
                </div>
              </div>

              {/* Insufficient Data Warning if coverage < 40% */}
              {matchScore.coverage_percentage < 40 && (
                <div className="p-3 rounded-xl border border-rose-500/40 bg-rose-500/10 text-xs text-rose-900 dark:text-rose-200 flex items-start gap-2.5">
                  <span className="text-sm">⚠️</span>
                  <div className="space-y-0.5">
                    <p className="font-semibold uppercase tracking-wider text-[11px]">
                      Insufficient Data Coverage ({matchScore.coverage_percentage}%)
                    </p>
                    <p className="text-[11px] leading-relaxed">
                      Less than 40% of scoring dimensions have verified data. This score is provisional, non-actionable, and cannot be used for application recommendations. Populate missing profile information or wait for verified organizer data.
                    </p>
                  </div>
                </div>
              )}

              {/* Eligibility Warning Banner if not ELIGIBLE */}
              {matchScore.eligibility_status !== "ELIGIBLE" && (
                <div className="p-3 rounded-xl border border-amber-500/40 bg-amber-500/10 text-xs text-amber-900 dark:text-amber-200 flex items-start gap-2.5">
                  <span className="text-sm">⚠️</span>
                  <div className="space-y-0.5">
                    <p className="font-semibold uppercase tracking-wider text-[11px]">
                      Eligibility Status: {matchScore.eligibility_status.replace("_", " ")}
                    </p>
                    <p className="text-[11px] leading-relaxed">
                      Compatibility fit does not override eligibility. You must meet all mandatory eligibility rules before dedicating resources or applying.
                    </p>
                  </div>
                </div>
              )}
            </div>

            {/* Scoring Factors Breakdown Grid */}
            <div className="space-y-3">
              <h3 className="text-xs font-mono uppercase text-muted-foreground tracking-wider">
                Scoring Breakdown by Dimension
              </h3>

              <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                {matchScore.factor_breakdowns.map((f) => (
                  <div
                    key={f.factor_id}
                    className="p-4 rounded-xl border border-border bg-card/40 space-y-2 text-xs"
                  >
                    <div className="flex items-center justify-between">
                      <div className="flex items-center gap-2">
                        <span className="font-semibold text-foreground text-xs">{f.factor_name}</span>
                        <span
                          className={`font-mono text-[9px] uppercase px-1.5 py-0.5 rounded font-semibold ${
                            f.status === "AVAILABLE"
                              ? "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20"
                              : f.status === "UNKNOWN_PROFILE_DATA"
                              ? "bg-amber-500/10 text-amber-600 dark:text-amber-400 border border-amber-500/20"
                              : f.status === "UNKNOWN_OPPORTUNITY_DATA"
                              ? "bg-slate-500/10 text-slate-600 dark:text-slate-400 border border-slate-500/20"
                              : "bg-muted text-muted-foreground border border-border"
                          }`}
                        >
                          {f.status === "AVAILABLE"
                            ? "Available"
                            : f.status === "UNKNOWN_PROFILE_DATA"
                            ? "Profile Incomplete"
                            : f.status === "UNKNOWN_OPPORTUNITY_DATA"
                            ? "Unspecified"
                            : "Deactivated"}
                        </span>
                      </div>
                      <span className="font-mono text-xs font-bold text-foreground">
                        {f.is_available ? `${f.earned_points} / ${f.max_points} pts` : `0 / ${f.max_points} pts (N/A)`}
                      </span>
                    </div>

                    {/* Progress Bar */}
                    <div className="w-full h-1.5 rounded-full bg-muted overflow-hidden">
                      <div
                        className={`h-full rounded-full transition-all duration-500 ${
                          f.is_available
                            ? f.earned_points / f.max_points >= 0.75
                              ? "bg-emerald-500"
                              : f.earned_points / f.max_points >= 0.4
                              ? "bg-amber-500"
                              : "bg-rose-500"
                            : "bg-muted-foreground/20"
                        }`}
                        style={{
                          width: `${f.is_available ? (f.earned_points / f.max_points) * 100 : 0}%`,
                        }}
                      />
                    </div>

                    <p className="text-[11px] text-muted-foreground leading-relaxed">
                      {f.explanation}
                    </p>

                    {f.matched_items.length > 0 && (
                      <div className="flex flex-wrap gap-1 pt-1">
                        {f.matched_items.map((item, idx) => (
                          <span
                            key={idx}
                            className="font-mono text-[9px] px-1.5 py-0.5 rounded bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20"
                          >
                            ✓ {item}
                          </span>
                        ))}
                      </div>
                    )}

                    {f.missing_items.length > 0 && (
                      <div className="flex flex-wrap gap-1 pt-0.5">
                        {f.missing_items.map((item, idx) => (
                          <span
                            key={idx}
                            className="font-mono text-[9px] px-1.5 py-0.5 rounded bg-rose-500/10 text-rose-600 dark:text-rose-400 border border-rose-500/20"
                          >
                            ✗ {item}
                          </span>
                        ))}
                      </div>
                    )}
                  </div>
                ))}
              </div>
            </div>

            {/* Improvement Recommendations Callout */}
            {matchScore.improvement_recommendations.length > 0 && (
              <div className="p-4 rounded-xl border border-border bg-card/40 space-y-2 text-xs">
                <span className="font-mono text-[10px] uppercase text-muted-foreground tracking-wider font-semibold">
                  Actionable Steps to Increase Fit
                </span>
                <ul className="space-y-1.5 text-xs text-foreground/90 pl-4 list-disc">
                  {matchScore.improvement_recommendations.map((rec, i) => (
                    <li key={i}>{rec}</li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        ) : (
          <div className="p-6 rounded-xl border border-dashed border-border text-center space-y-2">
            <p className="text-xs font-medium text-foreground">
              No match evaluation run yet for this opportunity.
            </p>
            <p className="text-[11px] text-muted-foreground max-w-md mx-auto">
              Click &ldquo;Calculate Opportunity Fit&rdquo; above to generate a transparent score breakdown comparing your profile against this event.
            </p>
          </div>
        )}
      </section>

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
