/** Two autonomous households over 30 civil days, with day 15 as a replay boundary. */
import { compareVillageBranches, hashState, holderBalances } from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { birthOfBranch, saveMonth, reopenMonth } from "./village-month-archive.ts";
import {
  DUE,
  MONTH_END,
  monthTimeline,
  type MonthClock,
  type MonthBatch,
} from "./village-month-calendar.ts";
import {
  startingState,
  commitInstant,
  visible,
  money,
  nextChoice,
  type Conditions,
  type MonthState,
} from "./village-month-events.ts";
import { readLease, tenantShelter } from "./village-month-lease.ts";

export { verifySnapshot } from "./village-month-archive.ts";

/** One point in the directed experiment's Cartesian product. */
export interface MonthVariant {
  readonly calendar: MonthClock;
  readonly late: boolean;
  readonly delivered: boolean;
  readonly restore: boolean;
  readonly read: "off" | "often" | "fault";
  readonly reverse: boolean;
}

const control: MonthVariant = {
  calendar: "queue",
  late: false,
  delivered: true,
  restore: false,
  read: "off",
  reverse: false,
};
const readers = ["off", "often", "fault"] as const;

/** Cartesian product of observers, schedulers, checkpoints, order and interventions. */
export function monthVariants(): MonthVariant[] {
  return Array.from({ length: 96 }, (_, index) => {
    const pair = Math.trunc(index / 3);
    return {
      read: readers[index % 3] ?? "off",
      calendar: pair % 2 === 0 ? "grid" : "queue",
      restore: Math.trunc(pair / 2) % 2 === 1,
      reverse: Math.trunc(pair / 4) % 2 === 1,
      late: Math.trunc(pair / 8) % 2 === 1,
      delivered: pair >= 16,
    };
  });
}

interface Reader {
  mode: MonthVariant["read"];
  seen: number;
  failed: number;
}

function report(reader: Reader, state: MonthState) {
  if (reader.mode === "off") return;
  const view = visible(state);
  reader.seen++;
  try {
    if (reader.mode === "fault") throw new Error("simulated broken reader");
    if (view.cash < 0) throw new Error("negative tenant cash");
  } catch (error) {
    if (!(error instanceof Error) || error.message !== "simulated broken reader") throw error;
    reader.failed++;
  }
}

function through(
  state: MonthState,
  rows: readonly MonthBatch[],
  options: Conditions,
  reader?: Reader,
) {
  let current = state;
  for (const row of rows) {
    const result = commitInstant(current, row, options);
    if (!result.committed) throw new Error("unconfirmed batch");
    current = result.state;
    if (reader) report(reader, current);
  }
  return current;
}

function replayDay15(options: Conditions) {
  const batches = monthTimeline("queue", !options.reverse);
  return through(
    startingState(options, batches),
    batches.filter((row) => row.at <= DUE),
    options,
  );
}

function assertRollback(state: MonthState, row: MonthBatch, options: Conditions) {
  const before = hashState(state);
  const aborted = commitInstant(state, row, options, true);
  if (aborted.committed || aborted.state !== state || hashState(state) !== before)
    throw new Error("partial publication");
  return true;
}

function untilDay15(rows: MonthBatch[], options: Conditions, reader: Reader) {
  const start = startingState(options, rows);
  const early = through(
    start,
    rows.filter((batch) => batch.at < DUE),
    options,
    reader,
  );
  const closing = rows.find((batch) => batch.at === DUE);
  if (!closing) throw new Error("missing contractual deadline");
  const branch = birthOfBranch(early, options.late, options.choices);
  const rolledBack = assertRollback(early, closing, options);
  const cut = through(early, [closing], options, reader);
  const saved = saveMonth(branch, cut);
  return {
    initial: hashState(start),
    prefix: branch.manifest.cut.root,
    branch,
    cut,
    rolledBack,
    ...saved,
  };
}

function receivers(state: MonthState) {
  const heard = new Set(state.encounter?.receipts.map((row) => row.resident));
  const { foundation } = state.homes;
  return foundation.households.map(({ id: household }) => {
    const residents = foundation.residences
      .filter((row) => row.household === household)
      .map((row) => row.resident);
    return { household, residents, informed: residents.filter((resident) => heard.has(resident)) };
  });
}

function evidence(state: MonthState, options: Conditions) {
  if (state.clock !== MONTH_END) throw new Error("incomplete month");
  const { homes, encounter, social, help, history } = state;
  return {
    ...money(state),
    clock: state.clock,
    days: homes.days.length,
    lease: readLease(state.lease, state.clock),
    rights: state.lease,
    shelter: tenantShelter(state.lease),
    accounts: homes.foundation.households.map(({ id: household }) =>
      holderBalances(homes.ledger, { kind: "HOUSEHOLD", household }),
    ),
    receipts: homes.ledger.receipts,
    entries: homes.ledger.entries,
    obligations: homes.ledger.obligations,
    visits: homes.visits,
    timeline: history,
    plans: homes.days,
    publishedAt: state.publishedAt,
    receivers: receivers(state),
    encounter,
    social,
    help,
    next: nextChoice(options.choices),
    final: hashState(state),
  };
}

/** Only the two interventions and the explicit choice series may affect the outcome. */
export function runMonth(changes: Partial<MonthVariant>, seed?: number) {
  const input = { ...control, ...changes };
  const options = {
    ...input,
    choices: { low: seed ?? 11, high: 23 },
    spontaneous: seed !== undefined,
  };
  const reader: Reader = { mode: input.read, seen: 0, failed: 0 };
  const batches = monthTimeline(input.calendar, input.reverse);
  const saved = untilDay15(batches, options, reader);
  const { initial, prefix, cut, snapshot, index, branch, rolledBack } = saved;
  const resume = input.restore ? reopenMonth(snapshot, branch, replayDay15(options)) : cut;
  const later = through(resume, resume.future, options, reader);
  return {
    initial,
    prefix,
    index,
    cut: money(cut),
    snapshot,
    rolledBack,
    proof: evidence(later, options),
    reads: reader.seen,
    failedReads: reader.failed,
  };
}

/** Compare a shared committed prefix with distinct paydays, varying no other input. */
export function controlPair() {
  const timely = runMonth({});
  const late = runMonth({ late: true });
  const comparison = must(compareVillageBranches(timely.index, late.index));
  return { timely, late, comparison };
}
