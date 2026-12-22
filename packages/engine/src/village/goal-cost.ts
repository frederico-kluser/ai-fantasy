/** Exact postponement, service and priority in a single common horizon. */
import { div } from "../domain/math.ts";
import type { Candidate, Current, Diary, Reservation, VillageGoalFrame } from "./goal-schema.ts";

const HOUR = 3600;

function priority(goal: Current, { reflections }: VillageGoalFrame) {
  if (goal.end) return 0;
  const { motive, importance, topic, deadline, at } = goal;
  const duty = motive === "COMMITMENT" || motive === "PARTNER_CARE";
  const recent = reflections.events.some((row) => row.proposition === topic && row.until >= at);
  const soon = deadline - reflections.at <= HOUR;
  return importance + (duty ? 1500 : 0) + (recent ? 500 : 0) + (soon ? 1000 : 0);
}

function charge(goal: Current, service: readonly Reservation[], at: number) {
  const until = Math.min(at, goal.end?.at ?? goal.deadline);
  let seconds = until - goal.at;
  for (const row of service) {
    if (row.goals.includes(goal.id)) seconds -= Math.max(0, Math.min(until, row.until) - row.from);
  }
  return seconds * goal.delayPerHour;
}

/** Retain fractional exposure across arbitrary review cuts. */
export function accounts(diary: Diary, frame: VillageGoalFrame) {
  const { from, until } = frame.leisure;
  const list = [...diary.projects.values()].sort((a, b) => a.id - b.id);
  return list.map((goal) => {
    const past = charge(goal, diary.reservations, from);
    const horizon = charge(goal, diary.reservations, until);
    const postponed = div(past, HOUR);
    const current = { ...goal, postponed, remainder: past % HOUR, priority: priority(goal, frame) };
    return { current, horizon, delay: div(horizon, HOUR) - postponed };
  });
}

export type Accounts = ReturnType<typeof accounts>;

/** A single service interval may cover several projects but occupies the person only once. */
function foregone(candidate: Candidate, entries: Accounts) {
  const served = new Set(candidate.goals);
  let delay = 0;
  for (const { current, horizon, delay: cost } of entries) {
    if (candidate.reason || !served.has(current.id)) delay += cost;
    else delay += div(horizon - current.delayPerHour * candidate.seconds, HOUR) - current.postponed;
  }
  return delay;
}

/** Normalize against the worst eligible choice, including waiting and weak alternatives. */
export function score(candidates: Candidate[], entries: Accounts) {
  const options = candidates.map((row) => {
    const delay = foregone(row, entries);
    return { ...row, delay, score: row.reason ? null : row.priority - delay };
  });
  let floor = 0;
  for (const row of options) if (row.score !== null) floor = Math.min(floor, row.score);
  return options.map((row) => ({ ...row, weight: row.score === null ? 0 : row.score - floor + 1 }));
}
