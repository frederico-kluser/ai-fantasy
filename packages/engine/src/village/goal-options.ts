/** Include every admitted and refused alternative in one personal comparison. */
import { URGENT } from "../domain/constants.ts";
import { refusal } from "./goal-calendar.ts";
import type { Accounts } from "./goal-cost.ts";
import type { Candidate, Current, Diary, Offer, VillageGoalFrame } from "./goal-schema.ts";
import { NEED_IDS } from "./needs-types.ts";

const wait: Candidate = {
  source: "WAIT",
  id: 0,
  goals: [],
  need: null,
  seconds: 0,
  money: 0,
  priority: 0,
  reason: null,
};

function blocked(goal: Current, until: number) {
  if (goal.end) return "CLOSED";
  if (goal.pause) return "SUSPENDED";
  return goal.deadline < until ? "DEADLINE" : null;
}

function tasks(offers: Offer[], entries: Accounts) {
  const index = new Map(entries.map(({ current }) => [current.id, current]));
  const candidates: Candidate[] = [];
  for (const { at, ...terms } of offers) {
    let priority = 0;
    let reason: string | null = null;
    for (const id of terms.goals) {
      const goal = index.get(id);
      if (!goal) return null;
      priority += goal.priority;
      reason ??= blocked(goal, at + terms.seconds);
    }
    candidates.push({ ...wait, ...terms, source: "TASK", priority, reason });
  }
  return candidates;
}

function materialOptions({ material }: VillageGoalFrame) {
  const rows: Candidate[] = [];
  for (const { id, cost, priority, state, reason } of material.goals) {
    const { money, seconds } = cost;
    const failure = state === "OPEN" ? null : (reason ?? state);
    rows.push({ ...wait, source: "MATERIAL", id, priority, money, seconds, reason: failure });
  }
  return rows.sort((a, b) => a.id - b.id);
}

function leisureOptions({ leisure }: VillageGoalFrame) {
  const rows: Candidate[] = [];
  const template = { ...wait, source: "LEISURE" as const, seconds: leisure.until - leisure.from };
  for (const { eventId, price, score } of leisure.options) {
    rows.push({ ...template, id: eventId, money: price, priority: score });
  }
  for (const { eventId, reason } of leisure.refused) {
    rows.push({ ...template, id: eventId, reason });
  }
  return rows.sort((a, b) => a.id - b.id);
}

function urgent({ body }: VillageGoalFrame) {
  const rows: Candidate[] = [];
  for (const [index, need] of NEED_IDS.entries()) {
    const deficit = body.levels[need];
    if (deficit >= URGENT)
      rows.push({ ...wait, source: "NEED", id: index + 1, need, priority: 10000 + deficit });
  }
  return rows;
}

/** A need requests real reassessment. It grants no relief and consumes no time here. */
export function choices(diary: Diary, frame: VillageGoalFrame, offers: Offer[], entries: Accounts) {
  const own = tasks(offers, entries);
  if (!own) return null;
  const contest = [...own, ...materialOptions(frame), ...leisureOptions(frame)];
  const checked = contest.map((row) => ({ ...row, reason: refusal(diary, frame, row) }));
  return [...checked, ...urgent(frame), wait];
}
