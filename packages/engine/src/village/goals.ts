/** Private life projects and competing uses of the same hour (MEN-02, ADR 0072). */
import { ok, err, type Result } from "../domain/result.ts";
import type { DeepReadonly } from "../presets/primitives.ts";
import type { VillageArchive } from "./archive.ts";
import { parseVillageArchive } from "./archive-schema.ts";
import type { Instant } from "./calendar.ts";
import { reconciled, reserve, reviewAt } from "./goal-calendar.ts";
import { accounts, score, type Accounts } from "./goal-cost.ts";
import { revise } from "./goal-lifecycle.ts";
import { choices } from "./goal-options.ts";
import { reviews, through, type Prefix } from "./goal-review.ts";
import {
  goalSchema,
  type Current,
  type Diary,
  type VillageGoalContext,
  type VillageGoalError,
  type VillageGoalFrame,
} from "./goal-schema.ts";

export type {
  VillageGoalRequest,
  VillageGoalFrame,
  VillageGoalContext,
  VillageGoalError,
} from "./goal-schema.ts";

function status(goal: Current, active: boolean) {
  switch (goal.end?.reason) {
    case "DEADLINE":
      return "EXPIRED";
    case "ABANDON":
      return "ABANDONED";
    case "REPLACE":
      return "REPLACED";
    case "COMPLETE":
    case "BEREAVEMENT":
      return "COMPLETED";
    default:
      if (goal.pause) return "SUSPENDED";
      return active ? "ACTIVE" : "DEFERRED";
  }
}

function report(
  entries: Accounts,
  options: ReturnType<typeof score>,
  next: number,
  service: readonly number[],
) {
  const active = new Set<number>(service);
  for (const row of options) if (!row.reason) for (const id of row.goals) active.add(id);
  return entries.map(({ current }) => {
    const state = status(current, active.has(current.id));
    const reason = state === "DEFERRED" ? "NO_OPPORTUNITY" : null;
    const nextReview = current.end ? null : Math.min(next, current.deadline);
    return { ...current, status: state, reason, nextReview };
  });
}

function snapshot(
  diary: Diary,
  frame: VillageGoalFrame,
  entries: Accounts,
  options: ReturnType<typeof score>,
) {
  const { history, reservations } = diary;
  const { from: at, until } = frame.leisure;
  const resident = frame.body.resident;
  const nextReview = reviewAt(diary, frame);
  const service = reservations.filter((row) => row.until > at).flatMap((row) => row.goals);
  const projects = report(entries, options, nextReview, service);
  const totalWeight = options.reduce((sum, row) => sum + row.weight, 0);
  const reservedSeconds = reservations.reduce((sum, row) => sum + row.until - row.from, 0);
  const postponed = projects.reduce((sum, row) => sum + row.postponed, 0);
  return {
    formatVersion: 1 as const,
    profile: 1 as const,
    resident,
    at,
    until,
    projects,
    history,
    options,
    totalWeight,
    reservations,
    reservedSeconds,
    postponed,
    nextReview,
  };
}

/** Options at the pre-decision opening and personal reservations up to and including this cut. */
export type VillageGoalAgenda = DeepReadonly<ReturnType<typeof snapshot>>;
type Outcome = Result<VillageGoalAgenda, VillageGoalError>;

function review(diary: Diary, frame: VillageGoalFrame, plan: Prefix, archive: VillageArchive) {
  const now = frame.leisure.from;
  if (!reconciled(diary, frame)) return err({ code: "INVALID_RESERVATION" } as const);
  if (!revise(diary, plan, frame, archive)) return err({ code: "INVALID_GOALS" } as const);
  const entries = accounts(diary, frame);
  const rows = choices(
    diary,
    frame,
    plan.offers.filter((row) => row.at === now),
    entries,
  );
  if (!rows) return err({ code: "INVALID_GOALS" } as const);
  const orders = plan.reservations.filter((row) => row.at === now);
  if (!reserve(diary, orders, rows)) return err({ code: "INVALID_RESERVATION" } as const);
  return ok({ entries, rows });
}

/**
 * Replay one resident's decisions through a closed instant. Only personal receipts explain
 * a loss. No roll, world action, payment or relief is performed by this projection.
 */
export function villageGoalsAt(ctx: VillageGoalContext, raw: unknown, at: Instant): Outcome {
  const parsed = goalSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_GOALS" });
  const archive = parseVillageArchive(ctx.archive);
  const schedule = reviews(ctx, parsed.data.resident, at);
  if (!archive.ok || !schedule) return err({ code: "INVALID_CONTEXT" });
  const plan = through(parsed.data, schedule.cuts, at);
  if (!plan) return err({ code: "INVALID_GOALS" });
  const diary: Diary = { projects: new Map(), history: [], reservations: [] };
  for (const frame of schedule.frames) {
    const result = review(diary, frame, plan, archive.value);
    if (!result.ok) return result;
    if (frame.leisure.from === at) {
      const { entries, rows } = result.value;
      return ok(snapshot(diary, frame, entries, score(rows, entries)));
    }
  }
  return err({ code: "INVALID_CONTEXT" });
}
