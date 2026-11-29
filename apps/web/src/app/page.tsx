"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  fetchOpportunities,
  fetchUserProfile,
  OpportunitySummary,
  UserProfile,
} from "@/lib/api";

export default function HomePage() {
  const [profile, setProfile] = useState<UserProfile | null>(null);
  const [featuredOpportunities, setFeaturedOpportunities] = useState<OpportunitySummary[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    async function loadData() {
      try {
        setLoading(true);
        const [profileRes, oppsRes] = await Promise.allSettled([
          fetchUserProfile(),
          fetchOpportunities({ per_page: 3, sort: "featured" }),
        ]);

        if (profileRes.status === "fulfilled") {
          setProfile(profileRes.value);
        }
        if (oppsRes.status === "fulfilled" && oppsRes.value) {
          setFeaturedOpportunities(oppsRes.value.data || []);
        }
      } catch {
        // Fallback gracefully
      } finally {
        setLoading(false);
      }
    }
    loadData();
  }, []);

  const formatUsd = (amount: number) => {
    return new Intl.NumberFormat("en-US", {
      style: "currency",
      currency: "USD",
      maximumFractionDigits: 0,
    }).format(amount);
  };

  const formatDate = (isoString: string) => {
    try {
      return new Date(isoString).toLocaleDateString("en-US", {
        month: "short",
        day: "numeric",
        year: "numeric",
      });
    } catch {
      return isoString;
    }
  };

  return (
    <div className="space-y-12">
      {/* Hero Section */}
      <section className="space-y-6 max-w-3xl">
        <div className="inline-flex items-center gap-2 px-3 py-1 text-xs font-mono rounded-full border border-emerald-500/20 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400">
          <span className="w-2 h-2 rounded-full bg-emerald-500 animate-pulse"></span>
          Evidence-Grounded Intelligence Active
        </div>

        <h1 className="text-4xl sm:text-5xl font-bold tracking-tight text-foreground leading-tight">
          Find the right opportunities.<br />
          Prove your eligibility.<br />
          <span className="bg-gradient-to-r from-emerald-600 to-teal-500 bg-clip-text text-transparent">
            Build an evidence-grounded strategy.
          </span>
        </h1>

        <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
          HackForge AI eliminates competition guesswork. We combine deterministic rule verification,
          transparent compatibility matching, and evidence-grounded project strategy scaffolding so you compete with confidence.
        </p>

        <div className="flex flex-wrap items-center gap-4 pt-2">
          <Link
            href="/opportunities"
            className="px-5 py-2.5 rounded-lg font-semibold text-sm bg-emerald-600 text-white hover:bg-emerald-700 transition-colors shadow-xs"
          >
            Explore Opportunities &rarr;
          </Link>
          <Link
            href="/profile"
            className="px-5 py-2.5 rounded-lg font-semibold text-sm border border-border bg-card hover:bg-muted transition-colors"
          >
            {profile ? "Manage Profile" : "Set Up Competitor Profile"}
          </Link>
        </div>
      </section>

      {/* User Journey Roadmap Cards */}
      <section className="space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-xs font-mono uppercase tracking-wider text-muted-foreground">
            The HackForge Workflow
          </h2>
          <span className="text-xs text-muted-foreground">End-to-End Execution Pipeline</span>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-6 gap-3">
          {[
            {
              step: "01",
              title: "Competitor Profile",
              desc: "Verified background, skill set, and available sprint hours.",
              href: "/profile",
              status: profile ? "CONFIGURED" : "ACTION REQUIRED",
              statusClass: profile
                ? "bg-emerald-500/10 text-emerald-600 border-emerald-500/20"
                : "bg-amber-500/10 text-amber-600 border-amber-500/20",
            },
            {
              step: "02",
              title: "Catalog Discovery",
              desc: "Verified hackathons, grants, and technical competitions.",
              href: "/opportunities",
              status: "LIVE CATALOG",
              statusClass: "bg-emerald-500/10 text-emerald-600 border-emerald-500/20",
            },
            {
              step: "03",
              title: "Eligibility Engine",
              desc: "Deterministic rule check with verbatim evidence citations.",
              href: "/opportunities",
              status: "DETERMINISTIC",
              statusClass: "bg-emerald-500/10 text-emerald-600 border-emerald-500/20",
            },
            {
              step: "04",
              title: "Compatibility Fit",
              desc: "Transparent dimension scoring across skills, tech, and hours.",
              href: "/opportunities",
              status: "EXPLAINABLE",
              statusClass: "bg-emerald-500/10 text-emerald-600 border-emerald-500/20",
            },
            {
              step: "05",
              title: "Strategy Intelligence",
              desc: "Concept ideation, architecture, roadmap, and risk register.",
              href: "/opportunities",
              status: "GENERATIVE",
              statusClass: "bg-emerald-500/10 text-emerald-600 border-emerald-500/20",
            },
            {
              step: "06",
              title: "Execution Workspace",
              desc: "Milestones, task checklist, and progress tracking.",
              href: "/opportunities",
              status: "ACTIVE",
              statusClass: "bg-emerald-500/10 text-emerald-600 border-emerald-500/20",
            },
          ].map((item) => (
            <Link
              key={item.step}
              href={item.href}
              className="p-4 rounded-xl border border-border bg-card/60 hover:bg-card hover:border-foreground/20 transition-all flex flex-col justify-between group"
            >
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <span className="font-mono text-xs font-bold text-muted-foreground group-hover:text-foreground">
                    {item.step}
                  </span>
                  <span
                    className={`font-mono text-[9px] px-1.5 py-0.5 rounded border ${item.statusClass}`}
                  >
                    {item.status}
                  </span>
                </div>
                <h3 className="font-semibold text-sm text-foreground">{item.title}</h3>
                <p className="text-xs text-muted-foreground leading-relaxed">{item.desc}</p>
              </div>
              <div className="text-[11px] font-medium text-emerald-600 dark:text-emerald-400 pt-3 flex items-center gap-1 group-hover:translate-x-0.5 transition-transform">
                Launch &rarr;
              </div>
            </Link>
          ))}
        </div>
      </section>

      {/* Profile Overview Card */}
      <section className="p-6 rounded-2xl border border-border bg-card/80 shadow-xs">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
          <div className="space-y-1">
            <div className="text-xs font-mono uppercase tracking-wider text-muted-foreground">
              Competitor Profile Status
            </div>
            {profile ? (
              <div>
                <h3 className="text-lg font-bold text-foreground">
                  {profile.full_name} ({profile.country_code})
                </h3>
                <p className="text-xs text-muted-foreground mt-0.5">
                  Experience: <span className="capitalize text-foreground font-medium">{profile.experience_level}</span> &bull; Available:{" "}
                  <span className="text-foreground font-medium">{profile.available_hours_per_week}h/week</span> &bull; Student:{" "}
                  <span className="text-foreground font-medium">{profile.is_student ? "Yes" : "No"}</span>
                </p>
                {profile.primary_technologies && profile.primary_technologies.length > 0 && (
                  <div className="flex flex-wrap gap-1 mt-2">
                    {profile.primary_technologies.slice(0, 6).map((tech) => (
                      <span
                        key={tech}
                        className="text-[10px] font-mono px-2 py-0.5 rounded bg-muted text-muted-foreground border border-border"
                      >
                        {tech}
                      </span>
                    ))}
                  </div>
                )}
              </div>
            ) : (
              <div>
                <h3 className="text-base font-semibold text-foreground">No Profile Initialized</h3>
                <p className="text-xs text-muted-foreground">
                  Create your profile to start receiving deterministic eligibility assessments and compatibility fit ratings.
                </p>
              </div>
            )}
          </div>

          <div className="shrink-0">
            <Link
              href="/profile"
              className="inline-flex items-center text-xs font-semibold px-4 py-2 rounded-md border border-border bg-secondary hover:bg-secondary/80 transition-colors"
            >
              {profile ? "Edit Profile & Availability" : "Initialize Profile"} &rarr;
            </Link>
          </div>
        </div>
      </section>

      {/* Featured Live Opportunities */}
      <section className="space-y-4">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-lg font-bold tracking-tight">Curated Opportunities</h2>
            <p className="text-xs text-muted-foreground">
              Official competitions, grants, and hackathons with verified rules.
            </p>
          </div>
          <Link
            href="/opportunities"
            className="text-xs font-semibold text-emerald-600 dark:text-emerald-400 hover:underline"
          >
            View all opportunities &rarr;
          </Link>
        </div>

        {loading ? (
          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 animate-pulse">
            {[1, 2, 3].map((i) => (
              <div key={i} className="h-44 rounded-xl border border-border bg-card p-4"></div>
            ))}
          </div>
        ) : featuredOpportunities.length > 0 ? (
          <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
            {featuredOpportunities.map((opp) => (
              <Link
                key={opp.id}
                href={`/opportunities/${opp.slug || opp.id}`}
                className="p-5 rounded-xl border border-border bg-card hover:border-foreground/30 transition-all flex flex-col justify-between group space-y-3 shadow-xs"
              >
                <div className="space-y-2">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[10px] font-mono uppercase px-2 py-0.5 rounded border border-border bg-muted text-muted-foreground">
                      {opp.category}
                    </span>
                    <span className="text-xs font-bold text-foreground">
                      {formatUsd(opp.total_prize_pool_usd)}
                    </span>
                  </div>

                  <h3 className="font-semibold text-sm text-foreground group-hover:text-emerald-600 transition-colors line-clamp-2">
                    {opp.title}
                  </h3>
                  <p className="text-xs text-muted-foreground line-clamp-2">
                    {opp.short_description}
                  </p>
                </div>

                <div className="border-t border-border pt-3 flex items-center justify-between text-[11px] text-muted-foreground">
                  <span>Due {formatDate(opp.submission_deadline_at)}</span>
                  <span className="text-emerald-600 dark:text-emerald-400 font-medium group-hover:translate-x-0.5 transition-transform">
                    Inspect &rarr;
                  </span>
                </div>
              </Link>
            ))}
          </div>
        ) : (
          <div className="p-8 text-center rounded-xl border border-dashed border-border text-sm text-muted-foreground">
            No opportunities currently featured. Explore the complete catalog.
          </div>
        )}
      </section>

      {/* System Invariants & Guarantees */}
      <section className="grid grid-cols-1 sm:grid-cols-3 gap-4 border-t border-border pt-8 text-xs text-muted-foreground">
        <div className="p-4 rounded-lg border border-border bg-card/40 space-y-1.5">
          <h4 className="font-semibold text-foreground">Evidence-First Rules</h4>
          <p>
            Every eligibility assessment maps directly to verbatim excerpts from official rules or sponsor terms.
          </p>
        </div>
        <div className="p-4 rounded-lg border border-border bg-card/40 space-y-1.5">
          <h4 className="font-semibold text-foreground">Explainable Fit Scoring</h4>
          <p>
            No black-box percentages. Compatibility scores expose exact weights across skills, tech stack, and time.
          </p>
        </div>
        <div className="p-4 rounded-lg border border-border bg-card/40 space-y-1.5">
          <h4 className="font-semibold text-foreground">Grounded Strategy</h4>
          <p>
            Generated concept roadmaps and architectures are tied directly to judging criteria and problem statements.
          </p>
        </div>
      </section>
    </div>
  );
}
