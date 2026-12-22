/** Ten years of related lives, with directed cases isolated from the sampled population. */
import {
  advanceVillageBirths,
  advanceVillageNeeds,
  canActAt,
  createVillageBirths,
  familyAt,
  hashState,
  projectVillageHealth,
  recordFamilyEvents,
  startVillageActivity,
  type VillageBirthState,
  type VillageMortality,
} from "@ai-fantasy/engine";
import { openBirthHousehold, openNaturalBirths } from "./village-births.ts";
import {
  decade,
  replayYears,
  validAdultYear,
  validDirectedYear,
} from "./village-demography-book.ts";
import { BIRTH, END, EMPTY, expose, pregnancy, reopen } from "./village-demography-open.ts";
import { factId, instant, residentId, unwrap } from "./village-housing-support.ts";
import { openHousehold } from "./village-needs.ts";

/** Keep eight stable identities without ancestry or new opportunities. */
export function withoutChildren() {
  const empty = openBirthHousehold("ADULTS");
  const assigned = empty.foundation.identities.residents.filter((row) => row.childOrdinal !== null);
  const state = unwrap(createVillageBirths(empty, EMPTY));
  const cuts = replayYears(empty);
  const book = decade(state, []);
  const mismatch = cuts.cuts.find(
    (row, i) => !validAdultYear(row) || row.ids.join() !== book.ledger[i]?.ids.join(),
  );
  return {
    ...book,
    initial: hashState(state),
    assignedOrdinals: assigned.length,
    cuts,
    divergence: book.divergence ?? cuts.divergence ?? mismatch?.at ?? null,
  };
}

function workEligibility() {
  const ctx = openHousehold();
  const from = ctx.life.instant + 1;
  const until = from + 1;
  const episodes = [{ fact: 690, resident: ctx.resident, cause: "INCAPACITY", from, until }];
  const book = { formatVersion: 1, episodes, care: [] };
  const rest = { activity: "REST", eventId: 32, place: 0, until: 32400, lead: 0 };
  const state = unwrap(startVillageActivity(ctx, rest));
  return [from - 1, from, until].map((at) => {
    const current = unwrap(advanceVillageNeeds(state, at));
    return unwrap(projectVillageHealth(current, book)).limits.canWork;
  });
}

function replaceCare(lost: VillageBirthState) {
  const at = lost.life.instant;
  const role = {
    kind: "CARE" as const,
    source: residentId(0),
    target: residentId(8),
    fact: factId(lost.foundation.identities.nextFact),
    at,
  };
  const family = unwrap(recordFamilyEvents(lost.life, lost.family, [role]));
  return unwrap(createVillageBirths({ ...lost, family }, EMPTY));
}

function missing(state: VillageBirthState) {
  const need = state.support.find((row) => row.dependent === 8);
  if (!need) throw new Error("Missing dependent");
  return need.unassigned;
}

function lineage(state: VillageBirthState) {
  const at = state.life.instant;
  const child = state.births[0]?.resident;
  if (child === undefined) throw new Error("Missing child");
  const parent = familyAt(state.family, child, at)?.parents[0];
  if (parent === undefined) throw new Error("Missing parent");
  const grandparent = familyAt(state.family, parent, at)?.parents[0];
  return [grandparent, parent, child];
}

function careLoss() {
  const { context, start } = pregnancy();
  const before = reopen(context, start, BIRTH - 1);
  const born = reopen(context, before, BIRTH);
  const shocks = [{ fact: 710, at: BIRTH + 1, cause: "ACCIDENT" as const }];
  const activities = [0, 1, 2].map((offset) => ({
    kind: "CARE" as const,
    eventId: 700 + offset,
    from: BIRTH + offset,
    until: BIRTH + offset + 1,
  }));
  const death = expose(born, 1, END, { shocks, activities });
  if (!death.terminal) throw new Error("Missing death");
  const { fact, resident, at } = death.terminal;
  const plan = { ...EMPTY, losses: [{ fact, resident, at }] };
  const opened = unwrap(createVillageBirths(born, plan));
  const lost = reopen(born, opened, at);
  return { born, death, lost, initial: hashState(start), before: hashState(before) };
}

/** Observe the pending responsibility in a restored state before transferring it. */
export function directedDecade() {
  const { born, death, lost, initial, before } = careLoss();
  const assigned = replaceCare(lost);
  const cuts = replayYears(assigned);
  const book = decade(born, [death]);
  const invalid = [BIRTH + 1, BIRTH + 2].filter((at) => !canActAt(death, instant(at)));
  const divergence = cuts.cuts.find(
    (row, i) => !validDirectedYear(row) || row.ids.join() !== book.ledger[i]?.ids.join(),
  );
  return {
    ...book,
    initial,
    before,
    born: hashState(born),
    loss: hashState(lost),
    assigned: hashState(assigned),
    cuts,
    lineage: lineage(born),
    pending: [missing(born), missing(lost), missing(assigned)],
    transferred: missing(lost) - missing(assigned),
    estate: death.estate?.dependents,
    actions: death.agenda.map((row) => row.status),
    released: death.agenda.slice(1).reduce((total, row) => total + row.seconds, 0),
    rejected: invalid.length,
    illegalActions: 2 - invalid.length,
    canWork: workEligibility(),
    divergence: book.divergence ?? cuts.divergence ?? divergence?.at ?? null,
  };
}

function receipts(clocks: VillageMortality[]) {
  return clocks.flatMap(({ terminal }) => {
    if (terminal === null) return [];
    const { at, fact, resident } = terminal;
    return [{ at, fact, resident }];
  });
}

function naturalClocks(low: number) {
  const start = openNaturalBirths();
  const key = { low, high: 23 };
  const founders = start.life.residents.map(({ resident }) =>
    expose(start, resident, END, { key }),
  );
  const plan = { ...start.plan, losses: receipts(founders).filter((row) => row.at <= BIRTH) };
  const context = openBirthHousehold();
  const initial = unwrap(createVillageBirths(context, plan));
  const born = unwrap(advanceVillageBirths(initial, BIRTH));
  const children = born.births.map((row) => expose(born, row.resident, END, { key }));
  const clocks = [...founders, ...children];
  const future = receipts(clocks).filter((row) => row.at > BIRTH);
  const cuts = replayYears(born, { ...EMPTY, losses: future });
  return { initial, born, clocks, cuts, key };
}

/** Run natural conception and mortality clocks only. Right-censor at ten years. */
export function naturalDecade(low = 11) {
  const { initial, born, clocks, cuts, key } = naturalClocks(low);
  const book = decade(born, clocks);
  const exposure = clocks.reduce((sum, row) => sum + row.risk.seconds, 0);
  const shocks = clocks.filter((row) => row.terminal !== null && row.terminal.source !== null);
  const directives = initial.plan.opportunities.filter((row) => row.mode === "DIRECTED");
  const mismatch = cuts.cuts.find((row, i) => row.ids.join() !== book.ledger[i]?.ids.join());
  const sameExposure = book.exposure === exposure;
  return {
    ...book,
    key,
    initial: hashState(initial),
    final: cuts.final,
    decisions: born.cases,
    forced: shocks.length + directives.length,
    sameExposure,
    checkedYears: cuts.cuts.length,
    identitiesAgree: mismatch === undefined,
    censored: clocks.filter((row) => row.terminal === null).length,
    divergence: book.divergence ?? cuts.divergence ?? mismatch?.at ?? (sameExposure ? null : END),
  };
}

/** Return the entire predeclared panel. A broken life cannot be silently omitted. */
export function naturalPanel() {
  const rows = Array.from({ length: 12 }, (_, low) => naturalDecade(low));
  const failed = rows.filter((row) => row.divergence !== null || row.forced > 0);
  return { rows, failed: failed.map((row) => row.key.low) };
}
