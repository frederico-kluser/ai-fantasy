/** Affordability uses one completed day of LAR-06, never a neighbor's balance. */
import { balanceOf, reservedOf } from "./ledger-query.ts";
import { routineContextError } from "./routine-check.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import type { Memory, Target, VillageMaterialContext } from "./material-schema.ts";
import type { ResidentId } from "./ids.ts";
import type { VillageVisits } from "./visits.ts";

function longestFree(visits: VillageVisits, resident: ResidentId, at: number, until: number) {
  const stays = visits.stays
    .filter((stay) => stay.resident === resident)
    .map(({ from, until }) => ({ from, until }));
  const moves = visits.moves
    .filter((move) => move.resident === resident)
    .map(({ departAt, arriveAt }) => ({ from: departAt, until: arriveAt }));
  const occupied = [...stays, ...moves].sort((a, b) => a.from - b.from || a.until - b.until);
  let cursor = at;
  let free = 0;
  for (const interval of occupied) {
    if (interval.from >= until) break;
    if (interval.from === interval.until) continue;
    free = Math.max(free, interval.from - cursor);
    cursor = Math.max(cursor, interval.until);
  }
  return Math.max(free, until - cursor);
}

/** Validate LAR-06 authority before reading the personal account. */
export function audited({ foundation, routine }: VillageMaterialContext) {
  const { ledger, visits, account, currency, money } = routine;
  if (routineContextError({ foundation, visits, ledger }, routine)) return false;
  return money.closing === balanceOf(ledger, account, currency);
}

export function budgetOf(routine: VillageMaterialContext["routine"], history: Memory, at: number) {
  const until = at + SECONDS_PER_DAY;
  const { currency, resident, visits, account, ledger } = routine;
  const reserved = reservedOf(ledger, account, currency);
  const cash = balanceOf(ledger, account, currency) - reserved;
  const line = history.credit;
  const credit = line && at < line.until ? line.amount : 0;
  return {
    currency,
    until,
    cash,
    reserved,
    credit,
    creditAlias: line?.alias ?? null,
    longestFree: longestFree(visits, resident, at, until),
  };
}

export type Budget = ReturnType<typeof budgetOf>;

export function obstacle(budget: Budget, target: Target, priority: number) {
  if (target.cost.money > budget.cash + budget.credit) return "FUNDS";
  if (target.cost.seconds > budget.longestFree) return "TIME";
  return priority > 0 ? null : "NO_GAIN";
}
