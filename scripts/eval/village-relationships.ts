/** Paired private readings at the exact divergence and at the preceding second. */
import {
  hashState,
  villageRelationshipAt,
  type VillageRelationship,
  type VillageRelationshipContext,
} from "@ai-fantasy/engine";
import { instantOf, must } from "./village-encounter-fixtures.ts";
import { START } from "./village-risk-fixtures.ts";
import {
  ACCEPT,
  BLOCK,
  FORGIVE,
  LATE,
  MEDIATE,
  PAIR,
  RECEIPT,
  REFUSE,
  accounts,
  actor,
  decisions,
  world,
  type Signal,
} from "./village-relationship-fixtures.ts";

const OTHER = { ...PAIR, resident: 5 };
const AUTHOR = { ...PAIR, resident: 0, other: 4, disputes: [], promises: [] };
const MEDIATION = { ...PAIR, other: 5, disputes: [], promises: [] };
function control(replay: boolean) {
  const environment = world(replay);
  const ordinary = accounts(replay, true, false);
  return (signals: Signal[] = [], claims = ordinary): VillageRelationshipContext => ({
    ...environment,
    claims,
    archive: decisions(signals, replay),
  });
}
type Build = ReturnType<typeof control>;
function read(context: VillageRelationshipContext, at: number, pair = PAIR) {
  return must(villageRelationshipAt(context, pair, instantOf(at)));
}

function trace(first: VillageRelationship, last: VillageRelationship) {
  return { before: hashState(first), after: hashState(last) };
}
function compare(first: VillageRelationshipContext, last: VillageRelationshipContext, at: number) {
  const priorEqual = hashState(read(first, at - 1)) === hashState(read(last, at - 1));
  const from = read(first, at);
  const to = read(last, at);
  return { at, priorEqual, ...trace(from, to) };
}
function speech(build: Build, replay: boolean) {
  const quiet = build();
  const original = build([], accounts(replay, false, false));
  const heard = build([], accounts(replay, true, true));
  const aged = build([], accounts(replay, true, true, true));
  const agedReason = must(aged.claims.read({ resident: 4, proposition: 7, at: LATE })).reason;
  const change = START + 1;
  const correction = read(quiet, change);
  const otherEqual =
    hashState(read(original, change, OTHER)) === hashState(read(quiet, change, OTHER));
  const testimony = read(heard, LATE);
  return {
    correction: {
      ...compare(original, quiet, change),
      otherEqual,
      version: correction.disputes[0]?.version,
      trust: correction.trust,
    },
    witness: {
      ...compare(quiet, heard, LATE),
      absent: read(quiet, LATE).conflict,
      present: testimony.conflict,
      trust: testimony.trust,
      agedReason,
      agedConflict: read(aged, LATE).conflict,
      witnesses: testimony.disputes[0]?.witnesses,
    },
  };
}
function payment(build: Build) {
  const before = build([ACCEPT]);
  const after = build([ACCEPT, RECEIPT]);
  const repeated = build([ACCEPT, RECEIPT, RECEIPT]);
  const result = read(after, RECEIPT.at);
  return {
    receipt: {
      ...compare(before, after, RECEIPT.at),
      control: read(before, RECEIPT.at).trust,
      paid: result.trust,
      duplicateEqual: hashState(result) === hashState(read(repeated, RECEIPT.at)),
    },
    choice: {
      forgiven: read(build([FORGIVE]), LATE).trust,
      accepted: read(before, LATE).trust,
      both: read(build([ACCEPT, FORGIVE, RECEIPT]), LATE).trust,
      rejected: read(build([REFUSE]), LATE).options,
    },
  };
}
function mediation(build: Build) {
  const closed = read(build([BLOCK]), LATE, MEDIATION);
  const allowed = read(build([BLOCK, MEDIATE]), LATE, MEDIATION);
  return { closed: closed.options, permitted: allowed.options, ...trace(closed, allowed) };
}
function reply(build: Build, replay: boolean) {
  const context = build([REFUSE]);
  const self = { ...context, conscience: actor(replay) };
  const before = read(self, START + 29, AUTHOR);
  const after = read(self, START + 30, AUTHOR);
  const stable = hashState(read(context, START + 30)) === hashState(read(self, START + 30));
  return {
    before: before.ownRepairs[0]?.answer,
    after: after.ownRepairs[0]?.answer,
    private: stable,
    initial: hashState(before),
    final: hashState(after),
  };
}

function journey(replay: boolean) {
  const build = control(replay);
  return {
    opening: hashState(read(build(), START - 1)),
    cases: {
      ...speech(build, replay),
      ...payment(build),
      mediation: mediation(build),
      author: reply(build, replay),
    },
  };
}

/** Rebuild the source inputs before repeating the cuts in a reordered encounter list. */
export function observeVillageRelationships() {
  const result = journey(false);
  return { ...result, final: hashState(result), reopened: hashState(journey(true)) };
}

function measured() {
  const result = observeVillageRelationships();
  const durations = Array.from({ length: 20 }, () => {
    const start = performance.now();
    const repeated = observeVillageRelationships();
    if (repeated.final !== result.final || repeated.reopened !== result.final)
      throw new Error("DIL-02 replay mismatch");
    return performance.now() - start;
  }).sort((a, b) => a - b);
  const meanMs = durations.reduce((sum, n) => sum + n, 0) / durations.length;
  return { ...result, runs: durations.length, meanMs, p95Ms: durations.at(18) };
}
if (import.meta.main) console.log(JSON.stringify(measured(), null, 2));
