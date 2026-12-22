/** Annual counts compared with an independent census of active identities. */
import {
  advanceVillageBirths,
  createVillageBirths,
  hashState,
  type VillageBirthContext,
  type VillageBirthState,
  type VillageMortality,
} from "@ai-fantasy/engine";
import { END, YEAR, EMPTY, reopen } from "./village-demography-open.ts";
import { unwrap } from "./village-housing-support.ts";

interface Life {
  id: number;
  from: number;
  until: number | null;
}

function yearOf(people: Life[], year: number) {
  const at = year * YEAR;
  const before = at - YEAR;
  const born = people.filter((row) => row.from > before && row.from <= at);
  const dead = people.filter((row) => row.until !== null && row.until > before && row.until <= at);
  const opening = people.filter((row) => row.from <= before && (row.until ?? END + 1) > before);
  const alive = people.filter((row) => row.from <= at && (row.until ?? END + 1) > at);
  const exposure = people.reduce((sum, row) => {
    const seconds = Math.min(row.until ?? at, at) - Math.max(before, row.from);
    return sum + Math.max(0, seconds);
  }, 0);
  const expected = opening.length + born.length - dead.length;
  const ids = alive.map((row) => row.id);
  return {
    year,
    opening: opening.length,
    births: born.length,
    deaths: dead.length,
    exposure,
    closing: ids.length,
    ids,
    balanced: expected === new Set(ids).size && expected === ids.length,
  };
}

/** Each founder and each birth enters once, including those still alive at the right edge. */
export function decade(ctx: VillageBirthState, exits: VillageMortality[]) {
  const born = new Map<number, number>(ctx.births.map((row) => [row.resident, row.at]));
  const end = new Map<number, number>();
  for (const { terminal } of exits) {
    if (terminal === null) continue;
    if (end.has(terminal.resident)) throw new Error("Duplicate death");
    end.set(terminal.resident, terminal.at);
  }
  const people = ctx.life.residents.map(({ resident: id }) => ({
    id,
    from: born.get(id) ?? 0,
    until: end.get(id) ?? null,
  }));
  const ledger = Array.from({ length: 10 }, (_, i) => yearOf(people, i + 1));
  const exposure = ledger.reduce((sum, row) => sum + row.exposure, 0);
  const failure = ledger.find((row) => !row.balanced);
  return {
    years: ledger.length,
    births: born.size,
    deaths: end.size,
    closing: ledger.at(-1)?.closing,
    divergence: failure?.year ?? null,
    ledger,
    exposure,
    digest: hashState(ledger),
  };
}

/** Restore each year against its actual opening and compare to one uninterrupted trajectory. */
export function replayYears(ctx: VillageBirthContext, plan: unknown = EMPTY) {
  const start = unwrap(createVillageBirths(ctx, plan));
  let state = start;
  const cuts = [];
  for (let year = 1; year <= 10; year += 1) {
    const at = year * YEAR;
    state = reopen(ctx, state, at);
    const direct = unwrap(advanceVillageBirths(start, at));
    const restored = hashState(state);
    const pending = state.support.reduce((sum, row) => sum + row.unassigned, 0);
    const departed = new Set(state.losses.map((row) => row.resident));
    const ids = state.life.residents.map((row) => row.resident).filter((id) => !departed.has(id));
    const active = ids.length;
    cuts.push({ at, active, ids, pending, restored, direct: hashState(direct) });
  }
  const mismatch = cuts.find((row) => row.restored !== row.direct);
  return { cuts, final: hashState(state), divergence: mismatch?.at ?? null };
}

interface Census {
  readonly ids: readonly number[];
  readonly pending: number;
}

/** Expected living identities and prior duty, independent of the replay implementation. */
export function validDirectedYear(row: Census) {
  return row.pending === 40 && row.ids.join() === "0,2,3,4,5,6,7,8";
}

/** Adults in the counterfactual control have no dependents throughout the decade. */
export function validAdultYear(row: Census) {
  return row.pending === 0 && row.ids.join() === "0,1,2,3,4,5,6,7";
}
