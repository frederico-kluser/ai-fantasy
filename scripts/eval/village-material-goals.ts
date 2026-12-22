/** Private comparison of the same rental, with one personal outcome on the second day. */
import {
  SECONDS_PER_DAY,
  advanceLife,
  allocateVillageDay,
  consolidateArchiveFact,
  createVillageLedger,
  emptyVillageArchive,
  emptyVillageVisits,
  formVillageTraits,
  hashState,
  indexVillageEpisodes,
  recordArchiveNews,
  recordFamilyEvents,
  villageMaterialGoalsAt,
  villageValuesAt,
  type ArchiveField,
  type ArchiveSubject,
  type RoutineDayOutcome,
  type VillageArchive,
} from "@ai-fantasy/engine";

import { must } from "./village-encounter-fixtures.ts";
import { openFamilyScenario } from "./village-family.ts";
import { instant, placeId, residentId } from "./village-housing-support.ts";
import { loadFoundation, loadOpening } from "./village-ledgers.ts";

const DAY = SECONDS_PER_DAY;
const END = 2 * DAY;

interface Entry {
  readonly at: number;
  readonly subject: ArchiveSubject;
  readonly flag: number;
  readonly value: number;
  readonly count?: number;
  readonly amount?: number;
  readonly term?: number;
  readonly resident?: number;
}

function receipt(archive: VillageArchive, row: Entry) {
  const at = instant(row.at);
  const resident = residentId(row.resident ?? 0);
  const field = (attribute: ArchiveField["attribute"], value: number): ArchiveField => ({
    attribute,
    value,
    subject: row.subject,
    origin: "DIRECT_HISTORY",
    cause: null,
    readers: [{ kind: "RESIDENT", resident }],
    visibleAt: at,
  });
  const fields = [field("FLAG", row.flag), field("VALUE", row.value)];
  if (row.count !== undefined) fields.push(field("COUNT", row.count));
  if (row.amount !== undefined) fields.push(field("AMOUNT", row.amount));
  if (row.term !== undefined) fields.push(field("TERM", row.term));
  const source = must(
    consolidateArchiveFact(archive, {
      kind: "OBSERVATION",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      fields,
    }),
  );
  return must(
    recordArchiveNews(source.archive, {
      source: { kind: "FACT", fact: source.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  ).archive;
}

function identity(id: number) {
  let archive = emptyVillageArchive();
  const experiences = [];
  for (let alias = 1; alias <= 8; alias++) {
    const at = 100 + alias;
    archive = receipt(archive, {
      at,
      subject: { kind: "SELF" },
      flag: 2,
      term: id,
      value: 10000,
      count: alias,
    });
    experiences.push({ at, alias, cause: alias, axis: "IDENTITY", target: { kind: "IDEAL", id } });
  }
  return { archive, experiences };
}

function offersAtHome(source: VillageArchive, hidden: number) {
  let archive = source;
  const here = { kind: "PLACE", place: placeId(0) } as const;
  const there = { kind: "PLACE", place: placeId(1) } as const;
  const poor = { amount: 10000, term: 0, count: 1000, value: 0 };
  archive = receipt(archive, { ...poor, at: 1000, flag: 610, subject: here });
  archive = receipt(archive, {
    at: 1001,
    subject: { kind: "RESIDENT", resident: residentId(2) },
    resident: 1,
    flag: 642,
    value: hidden,
  });
  archive = receipt(archive, {
    at: 1002,
    subject: there,
    flag: 630,
    amount: 5,
    count: 0,
    value: 1800,
  });
  archive = receipt(archive, { ...poor, at: 1002, subject: there, flag: 620, value: 10000 });
  archive = receipt(archive, {
    at: 1003,
    subject: there,
    flag: 631,
    amount: 2,
    count: 0,
    value: 300,
  });
  archive = receipt(archive, { ...poor, at: 1003, subject: there, flag: 621, term: 10000 });
  archive = receipt(archive, { ...poor, at: DAY + 60, subject: there, flag: 610, value: 10000 });
  return archive;
}

function history(id: number, hidden: number) {
  const source = identity(id);
  const archive = offersAtHome(source.archive, hidden);
  const values = { formatVersion: 1, resident: 0, experiences: source.experiences };
  const signals = [
    { at: 1000, alias: 9 },
    { at: DAY + 60, alias: 14 },
  ];
  const offers = [
    { at: 1002, alias: 10, features: 11 },
    { at: 1003, alias: 12, features: 13 },
  ];
  return { archive, request: { formatVersion: 1, resident: 0, values, signals, offers } };
}

function familyAtEnd(archive: VillageArchive) {
  const start = openFamilyScenario();
  const life = must(advanceLife(start.life, instant(END)));
  const family = must(recordFamilyEvents(life, start.family, []));
  const episodes = must(indexVillageEpisodes(archive));
  return must(
    formVillageTraits(
      { life, family, episodes },
      { formatVersion: 1, resident: 0, experiences: [] },
    ),
  );
}

function closing(previous?: RoutineDayOutcome) {
  const foundation = loadFoundation();
  const opened = previous ?? {
    ledger: must(createVillageLedger(foundation, loadOpening())),
    visits: emptyVillageVisits(),
  };
  const input = {
    formatVersion: 1,
    day: previous ? 1 : 0,
    resident: 0,
    account: 0,
    currency: 0,
    fatigue: 0,
    hunger: 0,
    leisureCooldown: 3600,
    offers: [],
  };
  return must(allocateVillageDay({ foundation, ...opened }, input));
}

/** One buy offer on the resident's current home for the MEN-02 comparison. */
export function purchaseAtOpening(includeProposal = true) {
  const start = identity(601);
  const subject = { kind: "PLACE", place: placeId(0) } as const;
  const home = { at: 1000, subject, amount: 10000, term: 0, count: 1000, value: 0, flag: 610 };
  const rental = receipt(start.archive, home);
  const proposal = receipt(rental, {
    at: 1002,
    subject,
    flag: 632,
    amount: 15,
    count: 0,
    value: 300,
  });
  const archive = receipt(proposal, { ...home, at: 1002, flag: 622, value: 10000 });
  const input = { formatVersion: 1, resident: 0, experiences: start.experiences };
  const request = {
    formatVersion: 1,
    resident: 0,
    values: input,
    signals: [{ at: 1000, alias: 9 }],
    offers: includeProposal ? [{ at: 1002, alias: 10, features: 11 }] : [],
  };
  const context = {
    archive,
    formation: familyAtEnd(archive),
    routine: closing(),
    foundation: loadFoundation(),
  };
  const material = must(villageMaterialGoalsAt(context, request, instant(DAY)));
  const values = must(villageValuesAt(context, input, instant(DAY)));
  return { archive, material, values };
}

function trace(id: number, hidden: number, reopen = false) {
  const { archive, request } = history(id, hidden);
  const start = closing();
  const formation = familyAtEnd(archive);
  const input: unknown = reopen ? JSON.parse(JSON.stringify(request)) : request;
  const source: unknown = reopen ? JSON.parse(JSON.stringify(archive)) : archive;
  const context = { archive: source, formation, routine: start, foundation: loadFoundation() };
  const first = must(villageMaterialGoalsAt(context, input, instant(DAY)));
  const second = must(
    villageMaterialGoalsAt({ ...context, routine: closing(start) }, input, instant(END)),
  );
  return { first, second, initial: hashState(first), final: hashState(second) };
}

function divergence(a: ReturnType<typeof trace>, b: ReturnType<typeof trace>) {
  if (a.initial !== b.initial) return DAY;
  return a.final === b.final ? null : END;
}

/** Personal projection, controls and the first divergent closed day if any. */
export function observeMaterialGoals() {
  const run = trace(601, 1000);
  const replay = trace(601, 1000, true);
  const hidden = trace(601, 10000);
  const autonomy = trace(603, 1000);
  return {
    from: DAY,
    until: END,
    initial: run.initial,
    final: run.final,
    restored: replay.final,
    divergence: divergence(run, replay),
    hiddenUnchanged: divergence(run, hidden) === null,
    shelter: run.first.needs.SHELTER.gap,
    first: run.first.goals[0]?.state,
    last: run.second.goals[0]?.state,
    end: run.second.goals[0]?.end,
    priorities: run.first.goals.map((goal) => goal.priority),
    control: autonomy.first.goals.map((goal) => goal.priority),
    budget: run.first.budget,
  };
}

function measured() {
  const result = observeMaterialGoals();
  const durations = Array.from({ length: 20 }, () => {
    const before = performance.now();
    if (hashState(observeMaterialGoals()) !== hashState(result))
      throw new Error("PSI-06 replay mismatch");
    return performance.now() - before;
  }).sort((a, b) => a - b);
  const meanMs = durations.reduce((total, current) => total + current, 0) / durations.length;
  return { ...result, runs: durations.length, meanMs, p95Ms: durations.at(18) };
}
if (import.meta.main) console.log(JSON.stringify(measured(), null, 2));
