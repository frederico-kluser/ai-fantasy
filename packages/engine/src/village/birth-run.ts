/** Closed civil-time cuts. Receipts break ties without relying on insertion order. */
import { err, ok } from "../domain/result.ts";
import { considerBirth, progressBirth } from "./birth-course.ts";
import { moveCase } from "./birth-household.ts";
import {
  BIRTH_STAGE,
  BIRTH_TERM,
  type BirthLoss,
  type BirthMove,
  type BirthOpportunity,
  type VillageBirthPlan,
} from "./birth-schema.ts";
import { applyLoss, currentSupport } from "./birth-support.ts";
import type { BirthResult, VillageBirthState } from "./birth-types.ts";
import type { Instant } from "./calendar.ts";
import { advanceLife } from "./life-state.ts";

const PRIORITY = { LOSS: 0, MOVE: 1, OUTCOME: 2, STAGE: 3, START: 4 } as const;
type Due =
  | { kind: "LOSS"; at: Instant; row: BirthLoss }
  | { kind: "MOVE"; at: Instant; row: BirthMove }
  | { kind: "START" | "STAGE" | "OUTCOME"; at: Instant; row: BirthOpportunity };

function agenda(plan: VillageBirthPlan): Due[] {
  const entries: Due[] = [];
  for (const row of plan.losses) entries.push({ kind: "LOSS", at: row.at, row });
  for (const row of plan.moves) entries.push({ kind: "MOVE", at: row.at, row });
  for (const row of plan.opportunities) {
    entries.push({ kind: "START", at: row.at, row });
    entries.push({ kind: "STAGE", at: (row.at + BIRTH_STAGE) as Instant, row });
    entries.push({ kind: "OUTCOME", at: (row.at + BIRTH_TERM) as Instant, row });
  }
  return entries.sort(
    (a, b) => a.at - b.at || PRIORITY[a.kind] - PRIORITY[b.kind] || a.row.fact - b.row.fact,
  );
}

function clock(state: VillageBirthState, at: Instant): BirthResult<VillageBirthState> {
  const life = advanceLife(state.life, at);
  if (!life.ok) return err({ code: "INVALID_INSTANT" });
  return ok({ ...state, life: life.value, family: { ...state.family, instant: at } });
}

function apply(state: VillageBirthState, event: Due): BirthResult<VillageBirthState> {
  if (event.kind === "LOSS") return applyLoss(state, event.row);
  if (event.kind === "MOVE") return moveCase(state, event.row);
  if (event.kind === "START") return considerBirth(state, event.row);
  return progressBirth(state, event.row);
}

function processInterval(
  state: VillageBirthState,
  start: number,
  target: number,
): BirthResult<VillageBirthState> {
  let current = state;
  for (const event of agenda(state.plan)) {
    if (event.at > target) break;
    if (event.at < start) continue;
    const ready = clock(current, event.at);
    if (!ready.ok) return ready;
    const changed = apply(ready.value, event);
    if (!changed.ok) return changed;
    current = changed.value;
  }
  return clock(current, target as Instant);
}

/** Process [since, since] at creation and (last, target] for every continuation. */
export function closeBirths(
  state: VillageBirthState,
  target: number,
  opening = false,
): BirthResult<VillageBirthState> {
  const prior = state.life.instant;
  if (!Number.isSafeInteger(target) || target < prior || target > 4_294_967_295)
    return err({ code: "INVALID_INSTANT" });
  if (!opening && prior === target) return ok(state);
  const final = processInterval(state, opening ? prior : prior + 1, target);
  if (!final.ok) return final;
  return ok({ ...final.value, support: currentSupport(final.value) });
}
