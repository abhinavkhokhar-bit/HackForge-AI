import type {
  CreateExecutionPlanRequest,
  CreateMilestoneRequest,
  CreateProfileRequest,
  CreateTaskRequest,
  EligibilityAssessment,
  ExecutionMilestone,
  ExecutionMilestoneWithTasks,
  ExecutionPlan,
  ExecutionPlanDetail,
  ExecutionProgress,
  ExecutionTask,
  MilestoneStatus,
  OpportunityDetail,
  OpportunityListQuery,
  OpportunityMatchScore,
  OpportunityStrategy,
  PaginatedOpportunitiesResponse,
  SavedOpportunityItem,
  TaskPriority,
  TaskStatus,
  UpdateExecutionPlanRequest,
  UpdateMilestoneRequest,
  UpdateProfileRequest,
  UpdateTaskRequest,
  UserProfile,
} from "../api";
import { DEMO_STORAGE_KEYS, DEMO_USER_ID } from "./config";
import {
  DEMO_OPPORTUNITIES,
  findDemoOpportunity,
  getDemoOpportunitySummaries,
} from "./dataset";
import {
  evaluateDemoEligibility,
  evaluateDemoMatch,
  generateDemoStrategy,
} from "./engines";

function readStorage<T>(key: string, fallback: T): T {
  if (typeof window === "undefined") return fallback;
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) return fallback;
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

function writeStorage<T>(key: string, value: T): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Ignore quota or private-mode errors gracefully
  }
}

function defaultDemoProfile(): UserProfile {
  const now = new Date().toISOString();
  return {
    user_id: DEMO_USER_ID,
    full_name: "Alex Rivera (Demo Competitor)",
    country_code: "US",
    residence_region: "California",
    birth_date: "2000-04-12",
    is_student: false,
    academic_institution: null,
    graduation_year: null,
    degree_level: "undergraduate",
    skills: [
      "Full-Stack Engineering",
      "Distributed Systems",
      "AI Agents",
      "Developer Tooling",
    ],
    primary_technologies: ["Rust", "TypeScript", "Next.js", "PostgreSQL", "Docker"],
    experience_level: "intermediate",
    available_hours_per_week: 15,
    portfolio_url: "https://example.org/demo-portfolio",
    github_handle: "alex-demo",
    created_at: now,
    updated_at: now,
  };
}

// ---------------------------------------------------------------------------
// Opportunities (Read-only curated sample catalog)
// ---------------------------------------------------------------------------

export function demoFetchOpportunities(
  query: OpportunityListQuery = {}
): PaginatedOpportunitiesResponse {
  const savedIds = new Set(demoFetchSaved().map((s) => s.opportunity_id));
  let items = getDemoOpportunitySummaries().map((o) => ({
    ...o,
    is_saved: savedIds.has(o.id),
  }));

  if (query.q && query.q.trim().length > 0) {
    const q = query.q.trim().toLowerCase();
    items = items.filter(
      (o) =>
        o.title.toLowerCase().includes(q) ||
        o.short_description.toLowerCase().includes(q) ||
        o.organization_name.toLowerCase().includes(q) ||
        o.technologies.some((t) => t.toLowerCase().includes(q))
    );
  }

  if (query.category) {
    items = items.filter((o) => o.category === query.category);
  }
  if (query.format) {
    items = items.filter((o) => o.format === query.format);
  }
  if (query.remote) {
    items = items.filter((o) => o.format === "online");
  }
  if (query.technology && query.technology.trim().length > 0) {
    const tech = query.technology.trim().toLowerCase();
    items = items.filter((o) =>
      o.technologies.some((t) => t.toLowerCase().includes(tech))
    );
  }
  if (query.status) {
    items = items.filter((o) => o.status === query.status);
  }

  switch (query.sort) {
    case "prize_desc":
      items = [...items].sort(
        (a, b) => b.total_prize_pool_usd - a.total_prize_pool_usd
      );
      break;
    case "featured":
      items = [...items].sort(
        (a, b) => Number(b.is_featured) - Number(a.is_featured)
      );
      break;
    case "deadline_desc":
      items = [...items].sort(
        (a, b) =>
          new Date(b.submission_deadline_at).getTime() -
          new Date(a.submission_deadline_at).getTime()
      );
      break;
    case "deadline_asc":
    default:
      items = [...items].sort(
        (a, b) =>
          new Date(a.submission_deadline_at).getTime() -
          new Date(b.submission_deadline_at).getTime()
      );
      break;
  }

  const page = Math.max(1, query.page ?? 1);
  const perPage = Math.max(1, query.per_page ?? 20);
  const totalRecords = items.length;
  const totalPages = Math.max(1, Math.ceil(totalRecords / perPage));
  const start = (page - 1) * perPage;

  return {
    data: items.slice(start, start + perPage),
    pagination: {
      page,
      page_size: perPage,
      total_records: totalRecords,
      total_pages: totalPages,
    },
  };
}

export function demoFetchOpportunityDetail(
  idOrSlug: string
): OpportunityDetail {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) {
    throw new Error(`Demo opportunity "${idOrSlug}" not found.`);
  }
  const savedIds = new Set(demoFetchSaved().map((s) => s.opportunity_id));
  return {
    ...rec.detail,
    is_saved: savedIds.has(rec.detail.id),
  };
}

// ---------------------------------------------------------------------------
// Profile (Browser-local)
// ---------------------------------------------------------------------------

export function demoFetchProfile(): UserProfile {
  const stored = readStorage<UserProfile | null>(
    DEMO_STORAGE_KEYS.profile,
    null
  );
  if (stored) return stored;
  const initial = defaultDemoProfile();
  writeStorage(DEMO_STORAGE_KEYS.profile, initial);
  return initial;
}

export function demoUpsertProfile(req: CreateProfileRequest): UserProfile {
  const existing = readStorage<UserProfile | null>(
    DEMO_STORAGE_KEYS.profile,
    null
  );
  const now = new Date().toISOString();
  const updated: UserProfile = {
    user_id: DEMO_USER_ID,
    full_name: req.full_name,
    country_code: req.country_code.toUpperCase(),
    residence_region: req.residence_region ?? null,
    birth_date: req.birth_date ?? existing?.birth_date ?? "",
    is_student: req.is_student,
    academic_institution: req.academic_institution ?? null,
    graduation_year: req.graduation_year ?? null,
    degree_level: req.degree_level ?? null,
    skills: req.skills ?? [],
    primary_technologies: req.primary_technologies ?? [],
    experience_level: req.experience_level,
    available_hours_per_week: req.available_hours_per_week ?? 15,
    portfolio_url: req.portfolio_url ?? null,
    github_handle: req.github_handle ?? null,
    created_at: existing?.created_at ?? now,
    updated_at: now,
  };
  writeStorage(DEMO_STORAGE_KEYS.profile, updated);
  return updated;
}

export function demoPatchProfile(req: UpdateProfileRequest): UserProfile {
  const current = demoFetchProfile();
  const updated: UserProfile = {
    ...current,
    ...req,
    birth_date: req.birth_date ?? current.birth_date,
    country_code: (req.country_code ?? current.country_code).toUpperCase(),
    updated_at: new Date().toISOString(),
  };
  writeStorage(DEMO_STORAGE_KEYS.profile, updated);
  return updated;
}

// ---------------------------------------------------------------------------
// Saved Opportunities (Browser-local)
// ---------------------------------------------------------------------------

export function demoFetchSaved(): SavedOpportunityItem[] {
  return readStorage<SavedOpportunityItem[]>(DEMO_STORAGE_KEYS.saved, []);
}

export function demoSaveOpportunity(
  opportunityId: string,
  notes?: string,
  priority = "medium"
): { id: string; opportunity_id: string; priority: string } {
  const rec = findDemoOpportunity(opportunityId);
  if (!rec) {
    throw new Error("Opportunity not found in demo dataset.");
  }
  const summary = getDemoOpportunitySummaries().find(
    (s) => s.id === rec.detail.id
  )!;
  const saved = demoFetchSaved().filter((s) => s.opportunity_id !== summary.id);
  const now = new Date().toISOString();
  const item: SavedOpportunityItem = {
    id: `demo-saved-${summary.id}`,
    opportunity_id: summary.id,
    created_at: now,
    priority,
    notes: notes ?? null,
    opportunity: { ...summary, is_saved: true },
  };
  const next = [item, ...saved];
  writeStorage(DEMO_STORAGE_KEYS.saved, next);
  return {
    id: item.id,
    opportunity_id: summary.id,
    priority,
  };
}

export function demoRemoveSaved(opportunityId: string): void {
  const rec = findDemoOpportunity(opportunityId);
  const targetId = rec ? rec.detail.id : opportunityId;
  const next = demoFetchSaved().filter((s) => s.opportunity_id !== targetId);
  writeStorage(DEMO_STORAGE_KEYS.saved, next);
}

// ---------------------------------------------------------------------------
// Eligibility & Matching & Strategy (Browser-local)
// ---------------------------------------------------------------------------

export function demoEvaluateEligibility(
  idOrSlug: string
): EligibilityAssessment {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) throw new Error("Opportunity not found.");
  const profile = demoFetchProfile();
  const result = evaluateDemoEligibility(rec, profile);
  const map = readStorage<Record<string, EligibilityAssessment>>(
    DEMO_STORAGE_KEYS.assessments,
    {}
  );
  map[rec.detail.id] = result;
  writeStorage(DEMO_STORAGE_KEYS.assessments, map);
  return result;
}

export function demoFetchEligibility(
  idOrSlug: string
): EligibilityAssessment | null {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) return null;
  const map = readStorage<Record<string, EligibilityAssessment>>(
    DEMO_STORAGE_KEYS.assessments,
    {}
  );
  return map[rec.detail.id] ?? null;
}

export function demoEvaluateMatch(idOrSlug: string): OpportunityMatchScore {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) throw new Error("Opportunity not found.");
  const profile = demoFetchProfile();
  const assessment = demoFetchEligibility(rec.detail.id);
  const result = evaluateDemoMatch(rec, profile, assessment);
  const map = readStorage<Record<string, OpportunityMatchScore>>(
    DEMO_STORAGE_KEYS.matches,
    {}
  );
  map[rec.detail.id] = result;
  writeStorage(DEMO_STORAGE_KEYS.matches, map);
  return result;
}

export function demoFetchMatch(idOrSlug: string): OpportunityMatchScore | null {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) return null;
  const map = readStorage<Record<string, OpportunityMatchScore>>(
    DEMO_STORAGE_KEYS.matches,
    {}
  );
  return map[rec.detail.id] ?? null;
}

export function demoFetchAllMatches(): OpportunityMatchScore[] {
  const map = readStorage<Record<string, OpportunityMatchScore>>(
    DEMO_STORAGE_KEYS.matches,
    {}
  );
  return Object.values(map).sort(
    (a, b) => b.overall_score - a.overall_score
  );
}

export function demoGenerateStrategy(idOrSlug: string): OpportunityStrategy {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) throw new Error("Opportunity not found.");
  const profile = demoFetchProfile();
  const assessment = demoFetchEligibility(rec.detail.id);
  const match = demoFetchMatch(rec.detail.id);
  const result = generateDemoStrategy(rec, profile, assessment, match);
  const map = readStorage<Record<string, OpportunityStrategy>>(
    DEMO_STORAGE_KEYS.strategies,
    {}
  );
  map[rec.detail.id] = result;
  writeStorage(DEMO_STORAGE_KEYS.strategies, map);
  return result;
}

export function demoFetchStrategy(
  idOrSlug: string
): OpportunityStrategy | null {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) return null;
  const map = readStorage<Record<string, OpportunityStrategy>>(
    DEMO_STORAGE_KEYS.strategies,
    {}
  );
  return map[rec.detail.id] ?? null;
}

export function demoFetchStrategyById(
  strategyId: string
): OpportunityStrategy | null {
  const map = readStorage<Record<string, OpportunityStrategy>>(
    DEMO_STORAGE_KEYS.strategies,
    {}
  );
  return Object.values(map).find((s) => s.id === strategyId) ?? null;
}

// ---------------------------------------------------------------------------
// Execution Workspace (Browser-local, deterministic plan IDs for static routes)
// ---------------------------------------------------------------------------

export function getDemoPlanIdForOpportunity(opportunityId: string): string {
  return `demo-plan-${opportunityId}`;
}

export function getAllStaticDemoPlanIds(): string[] {
  return DEMO_OPPORTUNITIES.map((o) =>
    getDemoPlanIdForOpportunity(o.detail.id)
  );
}

function recalculatePlanProgress(
  plan: ExecutionPlanDetail
): ExecutionPlanDetail {
  let totalTasks = 0;
  let completedTasks = 0;
  let inProgressTasks = 0;
  let blockedTasks = 0;
  let todoTasks = 0;

  for (const m of plan.milestones) {
    for (const t of m.tasks) {
      totalTasks += 1;
      if (t.status === "COMPLETED") completedTasks += 1;
      else if (t.status === "IN_PROGRESS") inProgressTasks += 1;
      else if (t.status === "BLOCKED") blockedTasks += 1;
      else todoTasks += 1;
    }
  }

  const totalMilestones = plan.milestones.length;
  const completedMilestones = plan.milestones.filter(
    (m) => m.milestone.status === "COMPLETED"
  ).length;

  const completionPercentage =
    totalTasks > 0
      ? Math.round((completedTasks / totalTasks) * 100)
      : totalMilestones > 0
      ? Math.round((completedMilestones / totalMilestones) * 100)
      : 0;

  const milestoneCompletionPercentage =
    totalMilestones > 0
      ? Math.round((completedMilestones / totalMilestones) * 100)
      : 0;

  const progress: ExecutionProgress = {
    plan_id: plan.plan.id,
    total_milestones: totalMilestones,
    completed_milestones: completedMilestones,
    milestone_completion_percentage: milestoneCompletionPercentage,
    total_tasks: totalTasks,
    completed_tasks: completedTasks,
    in_progress_tasks: inProgressTasks,
    blocked_tasks: blockedTasks,
    todo_tasks: todoTasks,
    completion_percentage: completionPercentage,
    is_empty_plan: totalTasks === 0 && totalMilestones === 0,
  };

  return {
    ...plan,
    progress,
  };
}

function readPlansMap(): Record<string, ExecutionPlanDetail> {
  return readStorage<Record<string, ExecutionPlanDetail>>(
    DEMO_STORAGE_KEYS.plans,
    {}
  );
}

function writePlansMap(map: Record<string, ExecutionPlanDetail>): void {
  writeStorage(DEMO_STORAGE_KEYS.plans, map);
}

export function demoCreateOrInitPlan(
  idOrSlug: string,
  req: CreateExecutionPlanRequest = {}
): ExecutionPlanDetail {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) throw new Error("Opportunity not found.");
  const opp = rec.detail;
  const planId = getDemoPlanIdForOpportunity(opp.id);

  const map = readPlansMap();
  if (map[planId]) {
    return map[planId];
  }

  const now = new Date().toISOString();
  const strategy = demoFetchStrategy(opp.id);
  const selectedConceptId =
    req.selected_concept_id ?? strategy?.recommended_concept_id ?? "concept-1";
  const selectedConcept = strategy?.concepts.find(
    (c) => c.id === selectedConceptId
  );

  const rawMilestones = strategy?.implementation_roadmap ?? [
    {
      name: "Foundation & Requirements Verification",
      objective: "Confirm eligibility and lock core architecture.",
      tasks: [
        "Verify mandatory eligibility rules against official guidelines",
        "Set up repository and reproducible local environment",
      ],
    },
    {
      name: "Core Implementation & Integration",
      objective: "Build and test the primary solution workflow.",
      tasks: [
        "Implement deterministic domain logic and unit tests",
        "Verify end-to-end UI flows and error states",
      ],
    },
  ];

  const milestones: ExecutionMilestoneWithTasks[] = rawMilestones.map(
    (rm, idx) => {
      const mId = `${planId}-m-${idx + 1}`;
      const milestone: ExecutionMilestone = {
        id: mId,
        execution_plan_id: planId,
        title: rm.name,
        description: rm.objective ?? null,
        sequence_order: idx + 1,
        status: "NOT_STARTED",
        target_date: null,
        completed_at: null,
        created_at: now,
        updated_at: now,
      };
      const tasks: ExecutionTask[] = (rm.tasks ?? []).map((tTitle, tIdx) => ({
        id: `${mId}-t-${tIdx + 1}`,
        execution_plan_id: planId,
        milestone_id: mId,
        title: tTitle,
        description: null,
        sequence_order: tIdx + 1,
        status: "TODO",
        priority: tIdx === 0 ? "HIGH" : "MEDIUM",
        target_date: null,
        notes: null,
        reference_url: null,
        completed_at: null,
        created_at: now,
        updated_at: now,
      }));
      return { milestone, tasks };
    }
  );

  const detail = recalculatePlanProgress({
    plan: {
      id: planId,
      user_id: DEMO_USER_ID,
      opportunity_id: opp.id,
      strategy_run_id: strategy?.id ?? null,
      selected_concept_id: selectedConceptId,
      title: req.title?.trim() || `${opp.title} — Execution Plan`,
      description:
        req.description?.trim() ||
        selectedConcept?.pitch ||
        opp.short_description,
      status: "IN_PROGRESS",
      start_date: req.start_date ?? now,
      target_completion_date:
        req.target_completion_date ?? opp.submission_deadline_at,
      created_at: now,
      updated_at: now,
    },
    milestones,
    unassigned_tasks: [],
    opportunity_title: opp.title,
    advisory_warnings: [
      "Browser-local demo execution plan (changes are saved in this browser only).",
    ],
    progress: {
      plan_id: planId,
      total_milestones: 0,
      completed_milestones: 0,
      milestone_completion_percentage: 0,
      total_tasks: 0,
      completed_tasks: 0,
      in_progress_tasks: 0,
      blocked_tasks: 0,
      todo_tasks: 0,
      completion_percentage: 0,
      is_empty_plan: true,
    },
  });

  map[planId] = detail;
  writePlansMap(map);
  return detail;
}

export function demoFetchOpportunityPlan(
  idOrSlug: string
): ExecutionPlanDetail | null {
  const rec = findDemoOpportunity(idOrSlug);
  if (!rec) return null;
  const planId = getDemoPlanIdForOpportunity(rec.detail.id);
  const map = readPlansMap();
  return map[planId] ?? null;
}

export function demoFetchPlanById(planId: string): ExecutionPlanDetail | null {
  const map = readPlansMap();
  return map[planId] ?? null;
}

export function demoFetchUserPlans(): ExecutionPlan[] {
  const map = readPlansMap();
  return Object.values(map)
    .map((d) => d.plan)
    .sort(
      (a, b) =>
        new Date(b.updated_at).getTime() - new Date(a.updated_at).getTime()
    );
}

export function demoUpdatePlan(
  planId: string,
  req: UpdateExecutionPlanRequest
): ExecutionPlanDetail {
  const map = readPlansMap();
  const existing = map[planId];
  if (!existing) throw new Error("Execution plan not found.");
  const updated = recalculatePlanProgress({
    ...existing,
    plan: {
      ...existing.plan,
      ...(req.title !== undefined ? { title: req.title } : {}),
      ...(req.description !== undefined
        ? { description: req.description }
        : {}),
      ...(req.status !== undefined ? { status: req.status } : {}),
      ...(req.selected_concept_id !== undefined
        ? { selected_concept_id: req.selected_concept_id }
        : {}),
      updated_at: new Date().toISOString(),
    },
  });
  map[planId] = updated;
  writePlansMap(map);
  return updated;
}

export function demoDeletePlan(planId: string): void {
  const map = readPlansMap();
  delete map[planId];
  writePlansMap(map);
}

export function demoCreateMilestone(
  planId: string,
  req: CreateMilestoneRequest
): ExecutionMilestone {
  const map = readPlansMap();
  const existing = map[planId];
  if (!existing) throw new Error("Execution plan not found.");
  const now = new Date().toISOString();
  const mId = `${planId}-m-${Date.now()}`;
  const milestone: ExecutionMilestone = {
    id: mId,
    execution_plan_id: planId,
    title: req.title,
    description: req.description ?? null,
    sequence_order: req.sequence_order ?? existing.milestones.length + 1,
    status: "NOT_STARTED",
    target_date: req.target_date ?? null,
    completed_at: null,
    created_at: now,
    updated_at: now,
  };
  map[planId] = recalculatePlanProgress({
    ...existing,
    plan: { ...existing.plan, updated_at: now },
    milestones: [...existing.milestones, { milestone, tasks: [] }],
  });
  writePlansMap(map);
  return milestone;
}

export function demoUpdateMilestone(
  milestoneId: string,
  req: UpdateMilestoneRequest
): ExecutionMilestone {
  const map = readPlansMap();
  const now = new Date().toISOString();
  for (const [planId, detail] of Object.entries(map)) {
    const idx = detail.milestones.findIndex(
      (m) => m.milestone.id === milestoneId
    );
    if (idx >= 0) {
      const prev = detail.milestones[idx].milestone;
      const nextStatus = (req.status ?? prev.status) as MilestoneStatus;
      const updatedMilestone: ExecutionMilestone = {
        ...prev,
        ...(req.title !== undefined ? { title: req.title } : {}),
        ...(req.description !== undefined
          ? { description: req.description }
          : {}),
        status: nextStatus,
        ...(req.target_date !== undefined
          ? { target_date: req.target_date }
          : {}),
        completed_at:
          nextStatus === "COMPLETED" ? prev.completed_at ?? now : null,
        updated_at: now,
      };
      const milestones = [...detail.milestones];
      milestones[idx] = { ...milestones[idx], milestone: updatedMilestone };
      map[planId] = recalculatePlanProgress({
        ...detail,
        plan: { ...detail.plan, updated_at: now },
        milestones,
      });
      writePlansMap(map);
      return updatedMilestone;
    }
  }
  throw new Error("Milestone not found.");
}

export function demoDeleteMilestone(milestoneId: string): void {
  const map = readPlansMap();
  const now = new Date().toISOString();
  for (const [planId, detail] of Object.entries(map)) {
    const nextMilestones = detail.milestones.filter(
      (m) => m.milestone.id !== milestoneId
    );
    if (nextMilestones.length !== detail.milestones.length) {
      map[planId] = recalculatePlanProgress({
        ...detail,
        plan: { ...detail.plan, updated_at: now },
        milestones: nextMilestones,
      });
      writePlansMap(map);
      return;
    }
  }
}

export function demoCreateTask(
  planId: string,
  req: CreateTaskRequest
): ExecutionTask {
  const map = readPlansMap();
  const existing = map[planId];
  if (!existing) throw new Error("Execution plan not found.");
  const now = new Date().toISOString();
  const tId = `${planId}-t-${Date.now()}`;
  const targetMilestoneId =
    req.milestone_id ?? existing.milestones[0]?.milestone.id ?? null;

  const task: ExecutionTask = {
    id: tId,
    execution_plan_id: planId,
    milestone_id: targetMilestoneId,
    title: req.title,
    description: req.description ?? null,
    sequence_order: req.sequence_order ?? 99,
    status: "TODO",
    priority: (req.priority ?? "MEDIUM") as TaskPriority,
    target_date: req.target_date ?? null,
    notes: req.notes ?? null,
    reference_url: req.reference_url ?? null,
    completed_at: null,
    created_at: now,
    updated_at: now,
  };

  const milestones = existing.milestones.map((m) =>
    m.milestone.id === targetMilestoneId
      ? { ...m, tasks: [...m.tasks, task] }
      : m
  );

  map[planId] = recalculatePlanProgress({
    ...existing,
    plan: { ...existing.plan, updated_at: now },
    milestones,
  });
  writePlansMap(map);
  return task;
}

export function demoUpdateTask(
  taskId: string,
  req: UpdateTaskRequest
): ExecutionTask {
  const map = readPlansMap();
  const now = new Date().toISOString();
  for (const [planId, detail] of Object.entries(map)) {
    for (let mIdx = 0; mIdx < detail.milestones.length; mIdx += 1) {
      const m = detail.milestones[mIdx];
      const tIdx = m.tasks.findIndex((t) => t.id === taskId);
      if (tIdx >= 0) {
        const prev = m.tasks[tIdx];
        const nextStatus = (req.status ?? prev.status) as TaskStatus;
        const updatedTask: ExecutionTask = {
          ...prev,
          ...(req.title !== undefined ? { title: req.title } : {}),
          ...(req.description !== undefined
            ? { description: req.description }
            : {}),
          status: nextStatus,
          ...(req.priority !== undefined
            ? { priority: req.priority as TaskPriority }
            : {}),
          ...(req.notes !== undefined ? { notes: req.notes } : {}),
          ...(req.reference_url !== undefined
            ? { reference_url: req.reference_url }
            : {}),
          completed_at:
            nextStatus === "COMPLETED" ? prev.completed_at ?? now : null,
          updated_at: now,
        };
        const tasks = [...m.tasks];
        tasks[tIdx] = updatedTask;
        const milestones = [...detail.milestones];
        milestones[mIdx] = { ...m, tasks };
        map[planId] = recalculatePlanProgress({
          ...detail,
          plan: { ...detail.plan, updated_at: now },
          milestones,
        });
        writePlansMap(map);
        return updatedTask;
      }
    }
  }
  throw new Error("Task not found.");
}

export function demoDeleteTask(taskId: string): void {
  const map = readPlansMap();
  const now = new Date().toISOString();
  for (const [planId, detail] of Object.entries(map)) {
    let changed = false;
    const milestones = detail.milestones.map((m) => {
      const filtered = m.tasks.filter((t) => t.id !== taskId);
      if (filtered.length !== m.tasks.length) changed = true;
      return { ...m, tasks: filtered };
    });
    if (changed) {
      map[planId] = recalculatePlanProgress({
        ...detail,
        plan: { ...detail.plan, updated_at: now },
        milestones,
      });
      writePlansMap(map);
      return;
    }
  }
}

export function demoFetchProgress(planId: string): ExecutionProgress {
  const plan = demoFetchPlanById(planId);
  if (!plan) throw new Error("Execution plan not found.");
  return plan.progress;
}
