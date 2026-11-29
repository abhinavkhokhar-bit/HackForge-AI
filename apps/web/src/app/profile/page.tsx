"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  fetchUserProfile,
  upsertUserProfile,
  UserProfile,
  CreateProfileRequest,
  DegreeLevel,
  ExperienceLevel,
  ApiClientError,
} from "@/lib/api";

const DEGREE_OPTIONS: { label: string; value: DegreeLevel }[] = [
  { label: "High School", value: "high_school" },
  { label: "Undergraduate", value: "undergraduate" },
  { label: "Master's Degree", value: "masters" },
  { label: "Ph.D. / Doctorate", value: "phd" },
  { label: "Coding Bootcamp", value: "bootcamp" },
  { label: "None / Self-Taught", value: "none" },
];

const EXPERIENCE_OPTIONS: { label: string; value: ExperienceLevel; desc: string }[] = [
  { label: "Beginner", value: "beginner", desc: "0-1 years of building projects" },
  { label: "Intermediate", value: "intermediate", desc: "1-3 years of active development" },
  { label: "Advanced", value: "advanced", desc: "3-5 years, strong architecture experience" },
  { label: "Expert", value: "expert", desc: "5+ years, systems leader or specialist" },
];

export default function ProfilePage() {
  const [profile, setProfile] = useState<UserProfile | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);

  // Form State
  const [fullName, setFullName] = useState("");
  const [countryCode, setCountryCode] = useState("US");
  const [residenceRegion, setResidenceRegion] = useState("");
  const [birthDate, setBirthDate] = useState("2000-01-01");
  const [isStudent, setIsStudent] = useState(false);
  const [academicInstitution, setAcademicInstitution] = useState("");
  const [graduationYear, setGraduationYear] = useState<string>("");
  const [degreeLevel, setDegreeLevel] = useState<DegreeLevel | "">("undergraduate");
  const [experienceLevel, setExperienceLevel] = useState<ExperienceLevel>("intermediate");
  const [availableHours, setAvailableHours] = useState<number>(15);
  const [skillsInput, setSkillsInput] = useState("");
  const [technologiesInput, setTechnologiesInput] = useState("");
  const [portfolioUrl, setPortfolioUrl] = useState("");
  const [githubHandle, setGithubHandle] = useState("");

  useEffect(() => {
    async function load() {
      try {
        setLoading(true);
        const data = await fetchUserProfile();
        if (data) {
          setProfile(data);
          setFullName(data.full_name || "");
          setCountryCode(data.country_code || "US");
          setResidenceRegion(data.residence_region || "");
          setBirthDate(data.birth_date || "2000-01-01");
          setIsStudent(data.is_student || false);
          setAcademicInstitution(data.academic_institution || "");
          setGraduationYear(data.graduation_year ? String(data.graduation_year) : "");
          setDegreeLevel(data.degree_level || "");
          setExperienceLevel(data.experience_level || "intermediate");
          setAvailableHours(data.available_hours_per_week || 15);
          setSkillsInput(data.skills ? data.skills.join(", ") : "");
          setTechnologiesInput(data.primary_technologies ? data.primary_technologies.join(", ") : "");
          setPortfolioUrl(data.portfolio_url || "");
          setGithubHandle(data.github_handle || "");
        }
      } catch (err: unknown) {
        if (err instanceof ApiClientError && err.status === 404) {
          // Profile not yet created
          setProfile(null);
        } else {
          setErrorMessage(err instanceof Error ? err.message : "Failed to load profile");
        }
      } finally {
        setLoading(false);
      }
    }
    load();
  }, []);

  const calculateCompleteness = () => {
    let score = 0;
    if (fullName.trim()) score += 15;
    if (countryCode.trim()) score += 15;
    if (birthDate) score += 15;
    if (skillsInput.trim()) score += 15;
    if (technologiesInput.trim()) score += 15;
    if (experienceLevel) score += 10;
    if (availableHours > 0) score += 10;
    if (portfolioUrl.trim() || githubHandle.trim()) score += 5;
    return Math.min(score, 100);
  };

  const completeness = calculateCompleteness();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setErrorMessage(null);
    setSuccessMessage(null);

    const trimmedName = fullName.trim();
    if (!trimmedName) {
      setErrorMessage("Full name is required.");
      return;
    }
    const cleanCountry = countryCode.trim().toUpperCase();
    if (!cleanCountry || cleanCountry.length !== 2) {
      setErrorMessage("Country code must be a 2-letter ISO alpha-2 code (e.g. US, CA, IN, GB).");
      return;
    }
    if (!birthDate) {
      setErrorMessage("Birth date is required for eligibility verification.");
      return;
    }

    const parsedSkills = skillsInput
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);

    const parsedTechnologies = technologiesInput
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);

    const payload: CreateProfileRequest = {
      full_name: trimmedName,
      country_code: cleanCountry,
      residence_region: residenceRegion.trim() ? residenceRegion.trim() : null,
      birth_date: birthDate,
      is_student: isStudent,
      academic_institution: academicInstitution.trim() ? academicInstitution.trim() : null,
      graduation_year: graduationYear ? parseInt(graduationYear, 10) : null,
      degree_level: degreeLevel ? degreeLevel : null,
      experience_level: experienceLevel,
      available_hours_per_week: Number(availableHours) || 15,
      skills: parsedSkills,
      primary_technologies: parsedTechnologies,
      portfolio_url: portfolioUrl.trim() ? portfolioUrl.trim() : null,
      github_handle: githubHandle.trim() ? githubHandle.trim() : null,
    };

    try {
      setSaving(true);
      const updated = await upsertUserProfile(payload);
      setProfile(updated);
      setSuccessMessage("Competitor profile successfully saved and synchronized with eligibility & matching engines!");
      window.scrollTo({ top: 0, behavior: "smooth" });
    } catch (err: unknown) {
      if (err instanceof ApiClientError && err.problem) {
        setErrorMessage(`${err.problem.title}: ${err.problem.detail}`);
      } else {
        setErrorMessage(err instanceof Error ? err.message : "Failed to save profile.");
      }
    } finally {
      setSaving(false);
    }
  };

  if (loading) {
    return (
      <div className="space-y-6 animate-pulse">
        <div className="h-8 bg-muted rounded-md w-1/3"></div>
        <div className="h-24 bg-muted rounded-lg"></div>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div className="h-64 bg-muted rounded-lg"></div>
          <div className="h-64 bg-muted rounded-lg"></div>
        </div>
      </div>
    );
  }

  return (
    <div className="space-y-8 max-w-4xl mx-auto">
      {/* Header */}
      <div>
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
          <div>
            <h1 className="text-3xl font-bold tracking-tight">Competitor Profile</h1>
            <p className="text-sm text-muted-foreground mt-1">
              Your verified profile powers deterministic eligibility screening, compatibility fit scoring, and strategy generation.
              {profile?.updated_at && (
                <span className="block text-xs font-mono text-emerald-600 dark:text-emerald-400 mt-0.5">
                  Synced: Last modified on {new Date(profile.updated_at).toLocaleDateString()}
                </span>
              )}
            </p>
          </div>
          <Link
            href="/opportunities"
            className="inline-flex items-center justify-center text-xs font-semibold px-4 py-2 rounded-md border border-border bg-secondary hover:bg-secondary/80 transition-colors"
          >
            Explore Opportunities &rarr;
          </Link>
        </div>
      </div>

      {/* Completeness Bar */}
      <div className="p-4 rounded-xl border border-border bg-card shadow-xs">
        <div className="flex items-center justify-between mb-2">
          <span className="text-sm font-semibold flex items-center gap-2">
            Profile Readiness
            <span className="text-xs font-normal text-muted-foreground">
              ({completeness}% complete)
            </span>
          </span>
          <span
            className={`text-xs px-2 py-0.5 rounded-full font-medium ${
              completeness >= 80
                ? "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20"
                : completeness >= 50
                ? "bg-amber-500/10 text-amber-600 dark:text-amber-400 border border-amber-500/20"
                : "bg-red-500/10 text-red-600 dark:text-red-400 border border-red-500/20"
            }`}
          >
            {completeness >= 80
              ? "High Compatibility Match Ready"
              : completeness >= 50
              ? "Partially Complete"
              : "Basic Details Missing"}
          </span>
        </div>
        <div className="w-full bg-muted rounded-full h-2.5 overflow-hidden">
          <div
            className={`h-2.5 rounded-full transition-all duration-500 ${
              completeness >= 80 ? "bg-emerald-500" : completeness >= 50 ? "bg-amber-500" : "bg-red-500"
            }`}
            style={{ width: `${completeness}%` }}
          ></div>
        </div>
        <p className="text-xs text-muted-foreground mt-2">
          <strong>Why this matters:</strong> Missing attributes cause the Eligibility Engine to report{" "}
          <span className="font-mono text-amber-600 dark:text-amber-400 font-medium">NEEDS_VERIFICATION</span> and cause the Matching Engine to apply missing-data uncertainty penalties.
        </p>
      </div>

      {/* Alerts */}
      {errorMessage && (
        <div className="p-4 rounded-lg bg-red-500/10 border border-red-500/20 text-red-600 dark:text-red-400 text-sm">
          <p className="font-semibold">Error saving profile:</p>
          <p className="mt-1">{errorMessage}</p>
        </div>
      )}

      {successMessage && (
        <div className="p-4 rounded-lg bg-emerald-500/10 border border-emerald-500/20 text-emerald-600 dark:text-emerald-400 text-sm flex items-center justify-between">
          <span>{successMessage}</span>
          <Link
            href="/opportunities"
            className="text-xs font-semibold underline underline-offset-2 hover:opacity-80 ml-4"
          >
            Browse matching opportunities &rarr;
          </Link>
        </div>
      )}

      {/* Form */}
      <form onSubmit={handleSubmit} className="space-y-8">
        {/* Section 1: Basic Identity & Jurisdiction */}
        <div className="p-6 rounded-xl border border-border bg-card space-y-4">
          <div className="border-b border-border pb-3">
            <h2 className="text-lg font-semibold">1. Identity & Location</h2>
            <p className="text-xs text-muted-foreground">
              Required for age restrictions, geographic sanctions, and jurisdiction-based eligibility rules.
            </p>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-xs font-medium text-foreground mb-1">
                Full Name <span className="text-red-500">*</span>
              </label>
              <input
                type="text"
                required
                maxLength={100}
                value={fullName}
                onChange={(e) => setFullName(e.target.value)}
                placeholder="Jane Doe"
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              />
            </div>

            <div>
              <label className="block text-xs font-medium text-foreground mb-1">
                Date of Birth <span className="text-red-500">*</span>
              </label>
              <input
                type="date"
                required
                value={birthDate}
                onChange={(e) => setBirthDate(e.target.value)}
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              />
              <p className="text-[11px] text-muted-foreground mt-1">
                Used to verify 18+ legal majority and youth eligibility tracks.
              </p>
            </div>

            <div>
              <label className="block text-xs font-medium text-foreground mb-1">
                Country of Residence (2-letter ISO) <span className="text-red-500">*</span>
              </label>
              <input
                type="text"
                required
                maxLength={2}
                value={countryCode}
                onChange={(e) => setCountryCode(e.target.value.toUpperCase())}
                placeholder="US"
                className="w-full px-3 py-2 text-sm font-mono uppercase rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              />
              <p className="text-[11px] text-muted-foreground mt-1">
                e.g. US, CA, IN, GB, DE, JP, FR
              </p>
            </div>

            <div>
              <label className="block text-xs font-medium text-foreground mb-1">
                State / Province / Region
              </label>
              <input
                type="text"
                maxLength={100}
                value={residenceRegion}
                onChange={(e) => setResidenceRegion(e.target.value)}
                placeholder="California, Ontario, Karnataka..."
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              />
            </div>
          </div>
        </div>

        {/* Section 2: Education & Student Status */}
        <div className="p-6 rounded-xl border border-border bg-card space-y-4">
          <div className="border-b border-border pb-3">
            <h2 className="text-lg font-semibold">2. Academic Status</h2>
            <p className="text-xs text-muted-foreground">
              Evaluated against student-only grants, hackathons, and fellowship tracks.
            </p>
          </div>

          <div className="flex items-center space-x-3 py-2">
            <input
              id="is_student"
              type="checkbox"
              checked={isStudent}
              onChange={(e) => setIsStudent(e.target.checked)}
              className="h-4 w-4 rounded border-border text-emerald-600 focus:ring-emerald-500"
            />
            <label htmlFor="is_student" className="text-sm font-medium text-foreground cursor-pointer">
              I am currently an active student
            </label>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-3 gap-4 pt-2">
            <div className="sm:col-span-1">
              <label className="block text-xs font-medium text-foreground mb-1">
                Highest Degree / Level
              </label>
              <select
                value={degreeLevel}
                onChange={(e) => setDegreeLevel(e.target.value as DegreeLevel)}
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              >
                <option value="">Select degree...</option>
                {DEGREE_OPTIONS.map((opt) => (
                  <option key={opt.value} value={opt.value}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </div>

            <div className="sm:col-span-1">
              <label className="block text-xs font-medium text-foreground mb-1">
                Academic Institution
              </label>
              <input
                type="text"
                maxLength={100}
                value={academicInstitution}
                onChange={(e) => setAcademicInstitution(e.target.value)}
                placeholder="e.g. UC Berkeley"
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              />
            </div>

            <div className="sm:col-span-1">
              <label className="block text-xs font-medium text-foreground mb-1">
                Graduation Year
              </label>
              <input
                type="number"
                min={1950}
                max={2035}
                value={graduationYear}
                onChange={(e) => setGraduationYear(e.target.value)}
                placeholder="2026"
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              />
            </div>
          </div>
        </div>

        {/* Section 3: Technical Skills & Experience */}
        <div className="p-6 rounded-xl border border-border bg-card space-y-4">
          <div className="border-b border-border pb-3">
            <h2 className="text-lg font-semibold">3. Skills & Technology Stack</h2>
            <p className="text-xs text-muted-foreground">
              Powers the Opportunity Compatibility Fit score (Skill, Tech, and Experience dimensions).
            </p>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-xs font-medium text-foreground mb-1">
                Experience Level <span className="text-red-500">*</span>
              </label>
              <select
                value={experienceLevel}
                onChange={(e) => setExperienceLevel(e.target.value as ExperienceLevel)}
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              >
                {EXPERIENCE_OPTIONS.map((opt) => (
                  <option key={opt.value} value={opt.value}>
                    {opt.label} — {opt.desc}
                  </option>
                ))}
              </select>
            </div>

            <div>
              <label className="block text-xs font-medium text-foreground mb-1">
                Weekly Available Hours <span className="text-red-500">*</span>
              </label>
              <input
                type="number"
                min={1}
                max={168}
                required
                value={availableHours}
                onChange={(e) => setAvailableHours(parseInt(e.target.value, 10) || 0)}
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              />
              <p className="text-[11px] text-muted-foreground mt-1">
                Used to determine sprint feasibility and milestone roadmap planning.
              </p>
            </div>
          </div>

          <div>
            <label className="block text-xs font-medium text-foreground mb-1">
              Core Skills (comma separated)
            </label>
            <input
              type="text"
              value={skillsInput}
              onChange={(e) => setSkillsInput(e.target.value)}
              placeholder="Full-Stack Engineering, Machine Learning, Smart Contracts, Distributed Systems, UI Design"
              className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
            />
            <p className="text-[11px] text-muted-foreground mt-1">
              Separated by commas. Matches against opportunity domain requirements.
            </p>
          </div>

          <div>
            <label className="block text-xs font-medium text-foreground mb-1">
              Primary Technologies & Frameworks (comma separated)
            </label>
            <input
              type="text"
              value={technologiesInput}
              onChange={(e) => setTechnologiesInput(e.target.value)}
              placeholder="Rust, TypeScript, Next.js, PostgreSQL, Docker, PyTorch, Tailwind CSS"
              className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
            />
            <p className="text-[11px] text-muted-foreground mt-1">
              Used directly by the Matching Engine to determine technology overlap and highlight missing prerequisites.
            </p>
          </div>
        </div>

        {/* Section 4: Public Profiles & Proof of Work */}
        <div className="p-6 rounded-xl border border-border bg-card space-y-4">
          <div className="border-b border-border pb-3">
            <h2 className="text-lg font-semibold">4. Proof of Work & Links</h2>
            <p className="text-xs text-muted-foreground">
              Optional links used in submission documentation and project concept scaffolding.
            </p>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-xs font-medium text-foreground mb-1">
                GitHub Handle
              </label>
              <div className="flex">
                <span className="inline-flex items-center px-3 text-xs border border-r-0 border-input bg-muted rounded-l-md text-muted-foreground">
                  github.com/
                </span>
                <input
                  type="text"
                  maxLength={50}
                  value={githubHandle}
                  onChange={(e) => setGithubHandle(e.target.value.replace(/^@/, ""))}
                  placeholder="octocat"
                  className="flex-1 px-3 py-2 text-sm rounded-r-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
                />
              </div>
            </div>

            <div>
              <label className="block text-xs font-medium text-foreground mb-1">
                Portfolio or Personal Website URL
              </label>
              <input
                type="url"
                maxLength={200}
                value={portfolioUrl}
                onChange={(e) => setPortfolioUrl(e.target.value)}
                placeholder="https://janedoe.dev"
                className="w-full px-3 py-2 text-sm rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
              />
            </div>
          </div>
        </div>

        {/* Action Button */}
        <div className="flex items-center justify-end gap-4 pt-4 border-t border-border">
          <Link
            href="/opportunities"
            className="text-sm font-medium text-muted-foreground hover:text-foreground transition-colors"
          >
            Cancel
          </Link>
          <button
            type="submit"
            disabled={saving}
            className="px-6 py-2.5 rounded-md font-semibold text-sm bg-emerald-600 text-white hover:bg-emerald-700 disabled:opacity-50 transition-colors shadow-xs flex items-center gap-2"
          >
            {saving ? (
              <>
                <svg className="animate-spin h-4 w-4 text-white" fill="none" viewBox="0 0 24 24">
                  <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
                  <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z"></path>
                </svg>
                Saving Profile...
              </>
            ) : (
              "Save Competitor Profile"
            )}
          </button>
        </div>
      </form>
    </div>
  );
}
