/** One private calendar for all commitments and reservations. */
import { URGENT } from "../domain/constants.ts";
import { freeBalanceOf } from "./ledger-query.ts";
import { nextNeedsWake } from "./needs-clock.ts";
import { NEED_IDS, type VillageNeedsState } from "./needs-types.ts";
import type { Booking, Candidate, Diary, Reservation, VillageGoalFrame } from "./goal-schema.ts";

type Span = Pick<Reservation, "from" | "until">;

function overlaps(a: Span, b: Span) {
  return a.from < b.until && b.from < a.until;
}

function occupied(body: VillageNeedsState, interval: Span) {
  const { resident, visits, history, active } = body;
  if (active && active.activity !== "WAIT" && overlaps(active, interval)) return true;
  if (history.some((row) => row.activity !== "WAIT" && overlaps(row, interval))) return true;
  if (visits.stays.some((row) => row.resident === resident && overlaps(row, interval))) return true;
  return visits.moves.some(
    ({ resident: id, departAt, arriveAt }) =>
      id === resident &&
      departAt < arriveAt &&
      overlaps({ from: departAt, until: arriveAt }, interval),
  );
}

function conflict({ body, reflections }: VillageGoalFrame, interval: Span) {
  if (occupied(body, interval)) return "BUSY";
  if (reflections.active && overlaps(reflections.active, interval)) return "REFLECTION";
  return reflections.events.some((row) => overlaps(row, interval)) ? "REFLECTION" : null;
}

/** Recheck earlier reservations against this actual calendar, including a reopened ending. */
export function reconciled(diary: Diary, frame: VillageGoalFrame) {
  return diary.reservations.every((row) => !conflict(frame, row));
}

// The hidden scheduler may already carry an interruption from a future episode.
function knownWake(body: VillageNeedsState) {
  if (!body.active) return null;
  const { restriction, ...planned } = body.active;
  const active = restriction?.reason === "HEALTH" ? planned : body.active;
  return nextNeedsWake({ ...body, active })?.at ?? null;
}

function nextRelease(body: VillageNeedsState, until: number) {
  const { visits, resident, life } = body;
  let next = until;
  for (const row of visits.stays) {
    if (row.resident === resident && row.until > life.instant) next = Math.min(next, row.until);
  }
  for (const move of visits.moves) {
    if (move.resident === resident && move.arriveAt > life.instant)
      next = Math.min(next, move.arriveAt);
  }
  return next;
}

export function reviewAt(diary: Diary, frame: VillageGoalFrame) {
  const { from, until } = frame.leisure;
  const wake = knownWake(frame.body) ?? until;
  let cut = Math.min(
    nextRelease(frame.body, until),
    wake,
    frame.reflections.active?.until ?? until,
  );
  for (const { until: end } of diary.reservations) if (end > from) cut = Math.min(cut, end);
  for (const row of diary.projects.values()) if (!row.end) cut = Math.min(cut, row.deadline);
  return cut;
}

function resources(diary: Diary, frame: VillageGoalFrame, row: Candidate) {
  const { body, material, leisure } = frame;
  const { ledger, account, currency } = body;
  const credit =
    row.source === "MATERIAL" && material.at === leisure.from ? material.budget.credit : 0;
  const committed = diary.reservations.reduce(
    (sum, r) => (r.from >= material.at ? sum + r.money : sum),
    0,
  );
  const ceiling = Math.max(0, material.budget.cash - committed);
  const cash = Math.min(ceiling, freeBalanceOf(ledger, account, currency));
  if (row.money > cash + credit) return "FUNDS";
  const wake = knownWake(body) ?? leisure.until;
  if (leisure.from + row.seconds > Math.min(leisure.until, wake)) return "TIME";
  return null;
}

/** Non-exclusive alternatives are compared against the same pre-decision opening. */
export function refusal(diary: Diary, frame: VillageGoalFrame, row: Candidate) {
  if (row.reason !== null) return row.reason;
  const { from } = frame.leisure;
  const interval = { from, until: from + row.seconds };
  if (diary.reservations.some((r) => r.source === row.source && r.id === row.id))
    return "ALREADY_RESERVED";
  if (NEED_IDS.some((need) => frame.body.levels[need] >= URGENT)) return "URGENT";
  if (diary.reservations.some((r) => overlaps(r, interval))) return "BUSY";
  return conflict(frame, interval) ?? resources(diary, frame, row);
}

/** Reserve one feasible interval without cash transfers or speculative work. */
export function reserve(diary: Diary, orders: Booking[], options: Candidate[]) {
  if (orders.length === 0) return true;
  const order = orders[0];
  if (!order || orders.length !== 1) return false;
  const { at, source, id } = order;
  const chosen = options.find((row) => row.source === source && row.id === id);
  if (!chosen || chosen.reason !== null || chosen.seconds <= 0) return false;
  diary.reservations.push({
    source,
    id,
    from: at,
    until: at + chosen.seconds,
    money: chosen.money,
    goals: chosen.goals,
  });
  return true;
}
