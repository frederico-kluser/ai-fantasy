/** Shared controls with a hard boundary between hypothetical and sampled occurrences. */
import {
  advanceVillageBirths,
  checkpointVillageBirths,
  createVillageBirths,
  createVillageLedger,
  emptyVillageArchive,
  mortalityAt,
  restoreVillageBirths,
  type MortalityRequest,
  type VillageBirthContext,
  type VillageBirthState,
} from "@ai-fantasy/engine";
import { openBirthHousehold } from "./village-births.ts";
import { instant, unwrap } from "./village-housing-support.ts";
import { loadOpening } from "./village-ledgers.ts";

export const DAY = 86_400;
export const YEAR = 365 * DAY;
export const END = 10 * YEAR;
export const BIRTH = 240 * DAY;
export const EMPTY = { formatVersion: 1, opportunities: [], moves: [], losses: [] };

/** No loss is assumed. Only a receipt from the terminal clock can close a role. */
export function pregnancy() {
  const context = openBirthHousehold();
  const opportunity = {
    fact: 20,
    at: 0,
    carrier: 0,
    parents: [0],
    caregivers: [1],
    context: "STEADY",
    mode: "DIRECTED",
    outcome: "BIRTH",
  };
  const moves = [{ fact: 21, at: 120 * DAY, resident: 0, to: 1, dependents: [] }];
  const plan = { ...EMPTY, opportunities: [opportunity], moves };
  return { context, start: unwrap(createVillageBirths(context, plan)) };
}

/** Check a stable opening against the serialized receipt of a later cut. */
export function reopen(ctx: VillageBirthContext, state: VillageBirthState, at: number) {
  const cut = unwrap(advanceVillageBirths(state, at));
  const saved = JSON.stringify(checkpointVillageBirths(cut));
  return unwrap(restoreVillageBirths(ctx, JSON.parse(saved)));
}

/** Evaluate an individual from entry until the requested limit or the first exit. */
export function expose(
  ctx: VillageBirthContext,
  resident: number,
  at: number,
  spec: Partial<MortalityRequest> = {},
) {
  const ledger = unwrap(createVillageLedger(ctx.foundation, loadOpening()));
  const opening = { ...ctx, ledger, archive: emptyVillageArchive() };
  const plan = {
    formatVersion: 1,
    resident,
    key: { low: 11, high: 23 },
    fact: Math.max(720, ctx.foundation.identities.nextFact) + resident,
    shocks: [],
    episodes: [],
    activities: [],
    messages: [],
    witnesses: [],
    payments: [],
    ...spec,
  };
  return unwrap(mortalityAt(opening, plan, instant(at)));
}
