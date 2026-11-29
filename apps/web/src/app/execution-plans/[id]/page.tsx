"use client";

import { useEffect, useState, use, useCallback } from "react";
import Link from "next/link";
import {
  fetchExecutionPlanById,
  updateExecutionPlan,
  deleteExecutionPlan,
  createExecutionMilestone,
  updateExecutionMilestone,
  deleteExecutionMilestone,
  createExecutionTask,
  updateExecutionTask,
  deleteExecutionTask,
  ExecutionPlanDetail,
  TaskStatus,
  TaskPriority,
  MilestoneStatus,
  PlanStatus,
  ApiClientError,
} from "@/lib/api";

export default function ExecutionWorkspacePage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const resolvedParams = use(params);
  const planId = resolvedParams.id;

  const [detail, setDetail] = useState<ExecutionPlanDetail | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [savingAction, setSavingAction] = useState<string | null>(null);

  // New Milestone Form State
  const [showAddMilestone, setShowAddMilestone] = useState(false);
  const [newMilestoneTitle, setNewMilestoneTitle] = useState("");
  const [newMilestoneDesc, setNewMilestoneDesc] = useState("");

  // New Task Form State per milestone
  const [activeNewTaskMilestoneId, setActiveNewTaskMilestoneId] = useState<string | null>(null);
  const [newTaskTitle, setNewTaskTitle] = useState("");
  const [newTaskPriority, setNewTaskPriority] = useState<TaskPriority>("MEDIUM");
  const [newTaskNotes, setNewTaskNotes] = useState("");
  const [newTaskRefUrl, setNewTaskRefUrl] = useState("");

  const loadPlan = useCallback(async () => {
    try {
      setLoading(true);
      setError(null);
      const data = await fetchExecutionPlanById(planId);
      if (data) {
        setDetail(data);
      } else {
        setError("Execution plan not found.");
      }
    } catch (err: unknown) {
      if (err instanceof ApiClientError && err.problem) {
        setError(`${err.problem.title}: ${err.problem.detail}`);
      } else {
        setError(err instanceof Error ? err.message : "Failed to load execution plan.");
      }
    } finally {
      setLoading(false);
    }
  }, [planId]);

  useEffect(() => {
    loadPlan();
  }, [loadPlan]);

  // Handle plan status change
  const handleUpdatePlanStatus = async (newStatus: PlanStatus) => {
    if (!detail) return;
    try {
      setSavingAction("Updating plan status...");
      const updated = await updateExecutionPlan(detail.plan.id, { status: newStatus });
      setDetail((prev) => (prev ? { ...prev, plan: updated } : prev));
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to update plan status");
    } finally {
      setSavingAction(null);
    }
  };

  // Handle task status toggle
  const handleTaskStatusChange = async (taskId: string, newStatus: TaskStatus) => {
    try {
      setSavingAction(`Updating task...`);
      await updateExecutionTask(taskId, { status: newStatus });
      await loadPlan(); // Refresh progress and hierarchy
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to update task status");
    } finally {
      setSavingAction(null);
    }
  };

  // Handle task priority change
  const handleTaskPriorityChange = async (taskId: string, newPriority: TaskPriority) => {
    try {
      setSavingAction(`Updating priority...`);
      await updateExecutionTask(taskId, { priority: newPriority });
      await loadPlan();
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to update task priority");
    } finally {
      setSavingAction(null);
    }
  };

  // Handle task delete
  const handleDeleteTask = async (taskId: string) => {
    if (!confirm("Are you sure you want to remove this task?")) return;
    try {
      setSavingAction("Deleting task...");
      await deleteExecutionTask(taskId);
      await loadPlan();
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to delete task");
    } finally {
      setSavingAction(null);
    }
  };

  // Handle milestone status change
  const handleMilestoneStatusChange = async (milestoneId: string, newStatus: MilestoneStatus) => {
    try {
      setSavingAction(`Updating milestone...`);
      await updateExecutionMilestone(milestoneId, { status: newStatus });
      await loadPlan();
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to update milestone status");
    } finally {
      setSavingAction(null);
    }
  };

  // Handle milestone delete
  const handleDeleteMilestone = async (milestoneId: string) => {
    if (!confirm("Are you sure you want to delete this milestone and all its tasks?")) return;
    try {
      setSavingAction("Deleting milestone...");
      await deleteExecutionMilestone(milestoneId);
      await loadPlan();
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to delete milestone");
    } finally {
      setSavingAction(null);
    }
  };

  // Handle add milestone
  const handleCreateMilestone = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newMilestoneTitle.trim() || !detail) return;
    try {
      setSavingAction("Creating milestone...");
      await createExecutionMilestone(detail.plan.id, {
        title: newMilestoneTitle.trim(),
        description: newMilestoneDesc.trim() || undefined,
        sequence_order: detail.milestones.length + 1,
      });
      setNewMilestoneTitle("");
      setNewMilestoneDesc("");
      setShowAddMilestone(false);
      await loadPlan();
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to create milestone");
    } finally {
      setSavingAction(null);
    }
  };

  // Handle add task
  const handleCreateTask = async (e: React.FormEvent, milestoneId?: string | null) => {
    e.preventDefault();
    if (!newTaskTitle.trim() || !detail) return;
    try {
      setSavingAction("Creating task...");
      await createExecutionTask(detail.plan.id, {
        milestone_id: milestoneId || undefined,
        title: newTaskTitle.trim(),
        priority: newTaskPriority,
        notes: newTaskNotes.trim() || undefined,
        reference_url: newTaskRefUrl.trim() || undefined,
      });
      setNewTaskTitle("");
      setNewTaskNotes("");
      setNewTaskRefUrl("");
      setActiveNewTaskMilestoneId(null);
      await loadPlan();
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to create task");
    } finally {
      setSavingAction(null);
    }
  };

  // Handle plan delete
  const handleDeletePlan = async () => {
    if (!detail) return;
    if (
      !confirm(
        "Are you sure you want to permanently delete this execution plan? All milestones and tasks will be erased."
      )
    ) {
      return;
    }
    try {
      setSavingAction("Deleting plan...");
      await deleteExecutionPlan(detail.plan.id);
      window.location.href = "/opportunities";
    } catch (err: unknown) {
      alert(err instanceof Error ? err.message : "Failed to delete execution plan");
      setSavingAction(null);
    }
  };

  if (loading) {
    return (
      <div className="space-y-6 max-w-4xl mx-auto animate-pulse">
        <div className="h-6 bg-muted rounded w-1/4"></div>
        <div className="h-32 bg-muted rounded-xl"></div>
        <div className="h-64 bg-muted rounded-xl"></div>
      </div>
    );
  }

  if (error || !detail) {
    return (
      <div className="p-8 rounded-xl border border-red-500/20 bg-red-500/5 text-center space-y-4 max-w-xl mx-auto">
        <p className="text-base font-bold text-red-600 dark:text-red-400">
          Execution Workspace Unavailable
        </p>
        <p className="text-xs text-muted-foreground">{error || "Record not found."}</p>
        <div>
          <Link
            href="/opportunities"
            className="inline-flex px-4 py-2 text-xs font-semibold rounded-md bg-foreground text-background hover:opacity-90 transition-opacity"
          >
            &larr; Back to Catalog
          </Link>
        </div>
      </div>
    );
  }

  const { plan, progress, milestones, unassigned_tasks, advisory_warnings } = detail;

  const getPriorityBadge = (priority: TaskPriority) => {
    switch (priority) {
      case "HIGH":
        return "bg-rose-500/10 text-rose-600 dark:text-rose-400 border-rose-500/20";
      case "MEDIUM":
        return "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20";
      case "LOW":
      default:
        return "bg-blue-500/10 text-blue-600 dark:text-blue-400 border-blue-500/20";
    }
  };

  const getTaskStatusBadge = (status: TaskStatus) => {
    switch (status) {
      case "COMPLETED":
        return "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border-emerald-500/20";
      case "IN_PROGRESS":
        return "bg-blue-500/10 text-blue-600 dark:text-blue-400 border-blue-500/20";
      case "BLOCKED":
        return "bg-rose-500/10 text-rose-600 dark:text-rose-400 border-rose-500/20";
      case "TODO":
      default:
        return "bg-muted text-muted-foreground border-border";
    }
  };

  return (
    <div className="space-y-8 max-w-5xl mx-auto">
      {/* Top Breadcrumb & Status */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-border pb-4">
        <div className="flex items-center gap-2 text-xs text-muted-foreground">
          <Link href="/opportunities" className="hover:text-foreground transition-colors">
            Opportunities
          </Link>
          <span>/</span>
          <Link
            href={`/opportunities/${plan.opportunity_id}`}
            className="hover:text-foreground transition-colors truncate max-w-xs font-medium text-foreground"
          >
            {detail.opportunity_title || "Opportunity"}
          </Link>
          <span>/</span>
          <span className="font-semibold text-emerald-600 dark:text-emerald-400">
            Execution Workspace
          </span>
        </div>

        {savingAction && (
          <span className="text-xs font-mono text-muted-foreground flex items-center gap-1.5 animate-pulse">
            <span className="w-2 h-2 rounded-full bg-emerald-500"></span>
            {savingAction}
          </span>
        )}
      </div>

      {/* Plan Header Card */}
      <div className="p-6 sm:p-8 rounded-2xl border border-border bg-card shadow-xs space-y-6">
        <div className="flex flex-col md:flex-row md:items-start justify-between gap-4">
          <div className="space-y-2 flex-1">
            <div className="flex flex-wrap items-center gap-2">
              <span className="text-[10px] font-mono uppercase px-2 py-0.5 rounded-full border border-emerald-500/20 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 font-bold">
                Project Execution Plan
              </span>
              {plan.selected_concept_id && (
                <span className="text-[10px] font-mono px-2 py-0.5 rounded border border-border bg-muted text-muted-foreground">
                  Concept: {plan.selected_concept_id}
                </span>
              )}
            </div>

            <h1 className="text-2xl sm:text-3xl font-bold tracking-tight text-foreground">
              {plan.title}
            </h1>

            {plan.description && (
              <p className="text-xs sm:text-sm text-muted-foreground leading-relaxed">
                {plan.description}
              </p>
            )}
          </div>

          {/* Plan Status Selector & Delete Button */}
          <div className="flex flex-col sm:flex-row items-start sm:items-center gap-2 shrink-0">
            <select
              value={plan.status}
              onChange={(e) => handleUpdatePlanStatus(e.target.value as PlanStatus)}
              className="text-xs font-semibold px-3 py-1.5 rounded-md border border-input bg-background focus:outline-hidden focus:ring-2 focus:ring-emerald-500"
            >
              <option value="NOT_STARTED">Not Started</option>
              <option value="IN_PROGRESS">In Progress</option>
              <option value="BLOCKED">Blocked</option>
              <option value="COMPLETED">Completed</option>
              <option value="ARCHIVED">Archived</option>
            </select>

            <button
              type="button"
              onClick={handleDeletePlan}
              className="text-xs text-muted-foreground hover:text-rose-500 px-2.5 py-1.5 rounded-md border border-border hover:bg-muted transition-colors"
              title="Delete this execution plan"
            >
              Delete Plan
            </button>
          </div>
        </div>

        {/* Progress & Milestone Metric Dashboard */}
        <div className="pt-4 border-t border-border space-y-3">
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2 text-xs">
            <div className="flex items-center gap-3">
              <span className="font-semibold text-foreground">
                Task Progress: {progress.completed_tasks} of {progress.total_tasks} completed
              </span>
              <span className="font-mono text-emerald-600 dark:text-emerald-400 font-bold">
                ({progress.completion_percentage}%)
              </span>
            </div>
            <div className="text-muted-foreground">
              Milestones: <strong className="text-foreground">{progress.completed_milestones}</strong> /{" "}
              {progress.total_milestones} done ({progress.milestone_completion_percentage}%)
            </div>
          </div>

          <div className="w-full bg-muted rounded-full h-3 overflow-hidden">
            <div
              className={`h-3 rounded-full transition-all duration-500 ${
                progress.completion_percentage === 100
                  ? "bg-emerald-500"
                  : progress.completion_percentage >= 50
                  ? "bg-teal-500"
                  : "bg-emerald-600"
              }`}
              style={{ width: `${progress.completion_percentage}%` }}
            ></div>
          </div>

          {progress.blocked_tasks > 0 && (
            <div className="p-2.5 rounded-md bg-rose-500/10 border border-rose-500/20 text-rose-600 dark:text-rose-400 text-xs flex items-center justify-between">
              <span>
                <strong>Warning:</strong> You have {progress.blocked_tasks}{" "}
                {progress.blocked_tasks === 1 ? "blocked task" : "blocked tasks"} that may impact project delivery.
              </span>
            </div>
          )}
        </div>
      </div>

      {/* Advisory Warnings & Invariants Notice */}
      {advisory_warnings && advisory_warnings.length > 0 && (
        <div className="p-4 rounded-xl border border-amber-500/20 bg-amber-500/5 space-y-1 text-xs">
          <span className="font-semibold text-amber-600 dark:text-amber-400 block">
            Advisory Notice:
          </span>
          <ul className="list-disc pl-4 text-muted-foreground space-y-0.5">
            {advisory_warnings.map((w, i) => (
              <li key={i}>{w}</li>
            ))}
          </ul>
        </div>
      )}

      {/* Compliance Grounding Banner */}
      <div className="p-4 rounded-xl border border-border bg-muted/20 text-xs text-muted-foreground flex items-start gap-3">
        <span className="text-lg leading-none mt-0.5">🛡️</span>
        <div>
          <strong className="text-foreground">Evidence-First Execution Invariant:</strong> Tasks and milestones help organize your sprint roadmap. Marking a task completed reflects competitor progress, but does not guarantee compliance with organizer rules. Always verify required deliverables against the official competition requirements before submission.
        </div>
      </div>

      {/* Milestones & Tasks Section */}
      <div className="space-y-6">
        <div className="flex items-center justify-between">
          <h2 className="text-lg font-bold tracking-tight">Project Milestones &amp; Tasks</h2>
          <button
            type="button"
            onClick={() => setShowAddMilestone(!showAddMilestone)}
            className="text-xs font-semibold px-3 py-1.5 rounded-md bg-emerald-600 text-white hover:bg-emerald-700 transition-colors shadow-xs"
          >
            {showAddMilestone ? "Cancel" : "+ Add Milestone"}
          </button>
        </div>

        {/* Add Milestone Form */}
        {showAddMilestone && (
          <form
            onSubmit={handleCreateMilestone}
            className="p-5 rounded-xl border border-border bg-card space-y-3 shadow-xs animate-in slide-in-from-top-2 duration-150"
          >
            <h3 className="text-xs font-mono uppercase font-bold tracking-wider">New Milestone</h3>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs font-medium text-foreground mb-1">
                  Milestone Title *
                </label>
                <input
                  type="text"
                  required
                  maxLength={200}
                  value={newMilestoneTitle}
                  onChange={(e) => setNewMilestoneTitle(e.target.value)}
                  placeholder="e.g. Phase 2: Live Prototype Integration"
                  className="w-full px-3 py-1.5 text-xs rounded-md border border-input bg-background focus:ring-2 focus:ring-emerald-500"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-foreground mb-1">
                  Description / Deliverables
                </label>
                <input
                  type="text"
                  value={newMilestoneDesc}
                  onChange={(e) => setNewMilestoneDesc(e.target.value)}
                  placeholder="Deliverables: working endpoints, demo script..."
                  className="w-full px-3 py-1.5 text-xs rounded-md border border-input bg-background focus:ring-2 focus:ring-emerald-500"
                />
              </div>
            </div>
            <div className="flex justify-end gap-2 pt-2">
              <button
                type="button"
                onClick={() => setShowAddMilestone(false)}
                className="px-3 py-1 text-xs rounded-md border border-border hover:bg-muted"
              >
                Cancel
              </button>
              <button
                type="submit"
                className="px-4 py-1 text-xs font-semibold rounded-md bg-emerald-600 text-white hover:bg-emerald-700"
              >
                Save Milestone
              </button>
            </div>
          </form>
        )}

        {/* Milestones List */}
        {milestones.length === 0 && unassigned_tasks.length === 0 && (
          <div className="p-12 text-center rounded-xl border border-dashed border-border text-sm text-muted-foreground space-y-2">
            <p className="font-semibold text-foreground">No milestones or tasks in this execution plan.</p>
            <p className="text-xs">
              Click &ldquo;+ Add Milestone&rdquo; above to start scaffolding your project execution.
            </p>
          </div>
        )}

        {milestones.map(({ milestone, tasks }) => (
          <div
            key={milestone.id}
            className="p-5 sm:p-6 rounded-2xl border border-border bg-card/60 shadow-xs space-y-4"
          >
            {/* Milestone Header */}
            <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 border-b border-border/70 pb-3">
              <div className="space-y-1">
                <div className="flex items-center gap-2">
                  <span className="font-mono text-xs font-bold text-muted-foreground">
                    #{milestone.sequence_order}
                  </span>
                  <h3 className="text-base font-bold text-foreground">{milestone.title}</h3>
                </div>
                {milestone.description && (
                  <p className="text-xs text-muted-foreground">{milestone.description}</p>
                )}
              </div>

              <div className="flex items-center gap-2 shrink-0">
                <select
                  value={milestone.status}
                  onChange={(e) =>
                    handleMilestoneStatusChange(milestone.id, e.target.value as MilestoneStatus)
                  }
                  className="text-xs px-2 py-1 rounded-md border border-input bg-background font-medium"
                >
                  <option value="NOT_STARTED">Not Started</option>
                  <option value="IN_PROGRESS">In Progress</option>
                  <option value="BLOCKED">Blocked</option>
                  <option value="COMPLETED">Completed</option>
                </select>

                <button
                  type="button"
                  onClick={() => handleDeleteMilestone(milestone.id)}
                  className="text-xs text-muted-foreground hover:text-rose-500 p-1"
                  title="Delete Milestone"
                >
                  🗑️
                </button>
              </div>
            </div>

            {/* Task Cards in this milestone */}
            <div className="space-y-2">
              {tasks.map((task) => (
                <div
                  key={task.id}
                  className="p-3.5 rounded-xl border border-border/70 bg-background/80 hover:border-foreground/20 transition-all flex flex-col sm:flex-row sm:items-center justify-between gap-3 text-xs"
                >
                  <div className="space-y-1 flex-1 min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <span
                        className={`text-[9px] font-mono px-2 py-0.5 rounded-full border ${getPriorityBadge(
                          task.priority
                        )}`}
                      >
                        {task.priority}
                      </span>
                      <span
                        className={`text-[9px] font-mono px-2 py-0.5 rounded-full border ${getTaskStatusBadge(
                          task.status
                        )}`}
                      >
                        {task.status.replace("_", " ")}
                      </span>
                    </div>

                    <p
                      className={`font-medium ${
                        task.status === "COMPLETED"
                          ? "line-through text-muted-foreground"
                          : "text-foreground"
                      }`}
                    >
                      {task.title}
                    </p>

                    {task.description && (
                      <p className="text-[11px] text-muted-foreground">{task.description}</p>
                    )}

                    {task.notes && (
                      <p className="text-[11px] text-muted-foreground italic">Note: {task.notes}</p>
                    )}

                    {task.reference_url && (
                      <a
                        href={task.reference_url}
                        target="_blank"
                        rel="noreferrer"
                        className="text-[11px] text-emerald-600 dark:text-emerald-400 hover:underline block truncate max-w-sm"
                      >
                        🔗 {task.reference_url}
                      </a>
                    )}
                  </div>

                  {/* Task Actions */}
                  <div className="flex items-center gap-2 shrink-0 pt-2 sm:pt-0 border-t sm:border-t-0 border-border">
                    <select
                      value={task.status}
                      onChange={(e) =>
                        handleTaskStatusChange(task.id, e.target.value as TaskStatus)
                      }
                      className="text-xs px-2 py-1 rounded-md border border-input bg-background"
                    >
                      <option value="TODO">To Do</option>
                      <option value="IN_PROGRESS">In Progress</option>
                      <option value="BLOCKED">Blocked</option>
                      <option value="COMPLETED">Completed</option>
                    </select>

                    <select
                      value={task.priority}
                      onChange={(e) =>
                        handleTaskPriorityChange(task.id, e.target.value as TaskPriority)
                      }
                      className="text-xs px-2 py-1 rounded-md border border-input bg-background"
                    >
                      <option value="LOW">Low</option>
                      <option value="MEDIUM">Medium</option>
                      <option value="HIGH">High</option>
                    </select>

                    <button
                      type="button"
                      onClick={() => handleDeleteTask(task.id)}
                      className="text-muted-foreground hover:text-rose-500 text-xs p-1"
                      title="Delete Task"
                    >
                      ✕
                    </button>
                  </div>
                </div>
              ))}
            </div>

            {/* Add Task Button or Form */}
            {activeNewTaskMilestoneId === milestone.id ? (
              <form
                onSubmit={(e) => handleCreateTask(e, milestone.id)}
                className="p-4 rounded-xl border border-border bg-muted/30 space-y-3 text-xs"
              >
                <div className="space-y-1">
                  <label className="block font-medium text-foreground">Task Title *</label>
                  <input
                    type="text"
                    required
                    maxLength={250}
                    value={newTaskTitle}
                    onChange={(e) => setNewTaskTitle(e.target.value)}
                    placeholder="e.g. Implement schema migration and RLS policies"
                    className="w-full px-3 py-1.5 rounded-md border border-input bg-background"
                  />
                </div>

                <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                  <div>
                    <label className="block font-medium text-foreground">Priority</label>
                    <select
                      value={newTaskPriority}
                      onChange={(e) => setNewTaskPriority(e.target.value as TaskPriority)}
                      className="w-full px-3 py-1.5 rounded-md border border-input bg-background"
                    >
                      <option value="LOW">Low</option>
                      <option value="MEDIUM">Medium</option>
                      <option value="HIGH">High</option>
                    </select>
                  </div>

                  <div>
                    <label className="block font-medium text-foreground">Reference URL (optional)</label>
                    <input
                      type="url"
                      value={newTaskRefUrl}
                      onChange={(e) => setNewTaskRefUrl(e.target.value)}
                      placeholder="https://github.com/..."
                      className="w-full px-3 py-1.5 rounded-md border border-input bg-background"
                    />
                  </div>
                </div>

                <div>
                  <label className="block font-medium text-foreground">Notes / Acceptance Criteria</label>
                  <input
                    type="text"
                    value={newTaskNotes}
                    onChange={(e) => setNewTaskNotes(e.target.value)}
                    placeholder="Must pass all regression test assertions..."
                    className="w-full px-3 py-1.5 rounded-md border border-input bg-background"
                  />
                </div>

                <div className="flex justify-end gap-2 pt-1">
                  <button
                    type="button"
                    onClick={() => setActiveNewTaskMilestoneId(null)}
                    className="px-3 py-1 rounded-md border border-border hover:bg-muted"
                  >
                    Cancel
                  </button>
                  <button
                    type="submit"
                    className="px-4 py-1 font-semibold rounded-md bg-emerald-600 text-white hover:bg-emerald-700"
                  >
                    Add Task
                  </button>
                </div>
              </form>
            ) : (
              <button
                type="button"
                onClick={() => {
                  setActiveNewTaskMilestoneId(milestone.id);
                  setNewTaskTitle("");
                  setNewTaskNotes("");
                  setNewTaskRefUrl("");
                }}
                className="w-full py-2 text-xs font-medium rounded-lg border border-dashed border-border hover:border-foreground/30 text-muted-foreground hover:text-foreground transition-colors text-center"
              >
                + Add Task to this Milestone
              </button>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}
