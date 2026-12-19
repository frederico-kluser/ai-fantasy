/**
 * Deterministic comparison of agenda structures for TEM-03 (R04): a linear
 * canonical list, a binary min-heap with lazy removal, and, for a known batch,
 * a single sort and a grid of instants with sorted buckets. The cases are the
 * four loads of the research: sparse, simultaneous, dense and cancelled. The
 * measurement counts key comparisons, scanned records and ghost pops, never a
 * wall-clock time, so it is reproducible on any machine.
 */
import { isDeepStrictEqual } from "node:util";

import {
  SCHEDULE_PHASES,
  compareScheduleEntries,
  type Instant,
  type ScheduleEntry,
  type SchedulePhase,
  type VillageFactId,
} from "@ai-fantasy/engine";

const PHASE_COUNT = SCHEDULE_PHASES.length;
const DEFAULT_SIZE = 2_048;
const SPARSE_WINDOW = 64;

/** One operation of the dynamic comparison workloads. */
export type ScheduleOperation =
  | { readonly kind: "ADD"; readonly entry: ScheduleEntry }
  | { readonly kind: "CANCEL"; readonly entry: ScheduleEntry }
  | { readonly kind: "POP" };

/** Result of the linear canonical list: all records are scanned for each pop. */
export interface LinearResult {
  readonly order: readonly string[];
  readonly scans: number;
  readonly comparisons: number;
}

/** Result of the binary min-heap with lazy removal of obsolete entries. */
export interface HeapResult {
  readonly order: readonly string[];
  readonly comparisons: number;
  readonly ghosts: number;
}

/** Result of sorting a known batch once. */
export interface SortResult {
  readonly order: readonly string[];
  readonly comparisons: number;
}

/** Result of grouping a known batch by instant and sorting each bucket. */
export interface GridResult {
  readonly order: readonly string[];
  readonly comparisons: number;
  readonly buckets: number;
}

/** Comparison row of one workload; parity is true when every strategy agrees. */
export interface ScenarioComparison {
  readonly name: string;
  readonly entries: number;
  readonly linear: LinearResult;
  readonly heap: HeapResult;
  readonly sorted: SortResult | null;
  readonly grid: GridResult | null;
  readonly parity: boolean;
}

interface Scenario {
  readonly name: string;
  readonly operations: readonly ScheduleOperation[];
  readonly batch: readonly ScheduleEntry[] | null;
}

interface ScanCounter {
  scans: number;
  comparisons: number;
}

interface HeapCounter {
  comparisons: number;
  ghosts: number;
}

function atEntry(entries: readonly ScheduleEntry[], index: number): ScheduleEntry {
  const entry = entries[index];
  if (entry === undefined) throw new RangeError("index outside the comparison array");
  return entry;
}

function phaseAt(index: number): SchedulePhase {
  const phase = SCHEDULE_PHASES[index % PHASE_COUNT];
  if (phase === undefined) throw new RangeError("phase outside the schedule catalog");
  return phase;
}

function makeEntry(
  id: number,
  second: number,
  phaseIndex: number,
  wave = 0,
  revision = 1,
): ScheduleEntry {
  // The comparison fixtures use safe integer ids and seconds; the brands exist only at compile time.
  return {
    eventId: id as VillageFactId,
    revision,
    instant: second as Instant,
    wave,
    phase: phaseAt(phaseIndex),
    cause: null,
  };
}

function keyOf(entry: ScheduleEntry): string {
  return `${entry.instant}/${entry.wave}/${entry.phase}/${entry.eventId}/${entry.revision}`;
}

function isLive(live: ReadonlyMap<VillageFactId, number>, entry: ScheduleEntry): boolean {
  return live.get(entry.eventId) === entry.revision;
}

function addOf(entry: ScheduleEntry): ScheduleOperation {
  return { kind: "ADD", entry };
}

const POP: ScheduleOperation = { kind: "POP" };

function pops(count: number): ScheduleOperation[] {
  return Array.from({ length: count }, () => POP);
}

function pickLinear(
  records: ScheduleEntry[],
  live: Map<VillageFactId, number>,
  counter: ScanCounter,
): ScheduleEntry | null {
  let best: ScheduleEntry | null = null;
  for (const record of records) {
    counter.scans += 1;
    if (!isLive(live, record)) continue;
    if (best !== null) {
      counter.comparisons += 1;
      if (compareScheduleEntries(record, best) >= 0) continue;
    }
    best = record;
  }
  if (best === null) return null;
  records.splice(records.indexOf(best), 1);
  live.delete(best.eventId);
  return best;
}

function applyLive(
  live: Map<VillageFactId, number>,
  operation: Exclude<ScheduleOperation, { readonly kind: "POP" }>,
): void {
  if (operation.kind === "ADD") {
    live.set(operation.entry.eventId, operation.entry.revision);
    return;
  }
  if (isLive(live, operation.entry)) live.delete(operation.entry.eventId);
}

function applyRecord(
  records: ScheduleEntry[],
  live: Map<VillageFactId, number>,
  operation: Exclude<ScheduleOperation, { readonly kind: "POP" }>,
): void {
  applyLive(live, operation);
  if (operation.kind === "ADD") records.push(operation.entry);
}

/** Runs the operations over an unsorted list that scans every record on pop. */
export function runLinear(operations: readonly ScheduleOperation[]): LinearResult {
  const records: ScheduleEntry[] = [];
  const live = new Map<VillageFactId, number>();
  const order: string[] = [];
  const counter: ScanCounter = { scans: 0, comparisons: 0 };
  for (const operation of operations) {
    if (operation.kind === "POP") {
      const picked = pickLinear(records, live, counter);
      if (picked !== null) order.push(keyOf(picked));
    } else {
      applyRecord(records, live, operation);
    }
  }
  return { order, scans: counter.scans, comparisons: counter.comparisons };
}

function siftUp(items: ScheduleEntry[], index: number, counter: HeapCounter): void {
  let child = index;
  while (child > 0) {
    const parent = (child - 1) >>> 1;
    counter.comparisons += 1;
    if (compareScheduleEntries(atEntry(items, child), atEntry(items, parent)) >= 0) break;
    const parentEntry = atEntry(items, parent);
    const childEntry = atEntry(items, child);
    items[parent] = childEntry;
    items[child] = parentEntry;
    child = parent;
  }
}

function siftDown(items: ScheduleEntry[], index: number, counter: HeapCounter): void {
  let parent = index;
  let left = parent * 2 + 1;
  while (left < items.length) {
    const right = left + 1;
    let smallest = left;
    if (right < items.length) {
      counter.comparisons += 1;
      if (compareScheduleEntries(atEntry(items, right), atEntry(items, left)) < 0) {
        smallest = right;
      }
    }
    counter.comparisons += 1;
    if (compareScheduleEntries(atEntry(items, parent), atEntry(items, smallest)) <= 0) break;
    const first = atEntry(items, parent);
    const second = atEntry(items, smallest);
    items[parent] = second;
    items[smallest] = first;
    parent = smallest;
    left = parent * 2 + 1;
  }
}

function heapPush(items: ScheduleEntry[], entry: ScheduleEntry, counter: HeapCounter): void {
  items.push(entry);
  siftUp(items, items.length - 1, counter);
}

function heapPop(items: ScheduleEntry[], counter: HeapCounter): ScheduleEntry | undefined {
  if (items.length === 0) return undefined;
  const top = atEntry(items, 0);
  const last = items.pop();
  if (last !== undefined && items.length > 0) {
    items[0] = last;
    siftDown(items, 0, counter);
  }
  return top;
}

function heapPick(
  items: ScheduleEntry[],
  live: Map<VillageFactId, number>,
  counter: HeapCounter,
): ScheduleEntry | null {
  while (items.length > 0) {
    const top = heapPop(items, counter);
    if (top === undefined) return null;
    if (isLive(live, top)) {
      live.delete(top.eventId);
      return top;
    }
    counter.ghosts += 1;
  }
  return null;
}

function applyHeapRecord(
  items: ScheduleEntry[],
  live: Map<VillageFactId, number>,
  operation: Exclude<ScheduleOperation, { readonly kind: "POP" }>,
  counter: HeapCounter,
): void {
  applyLive(live, operation);
  if (operation.kind === "ADD") heapPush(items, operation.entry, counter);
}

/** Runs the operations over a binary min-heap that skips stale entries lazily. */
export function runHeap(operations: readonly ScheduleOperation[]): HeapResult {
  const items: ScheduleEntry[] = [];
  const live = new Map<VillageFactId, number>();
  const order: string[] = [];
  const counter: HeapCounter = { comparisons: 0, ghosts: 0 };
  for (const operation of operations) {
    if (operation.kind === "POP") {
      const picked = heapPick(items, live, counter);
      if (picked !== null) order.push(keyOf(picked));
    } else {
      applyHeapRecord(items, live, operation, counter);
    }
  }
  return { order, comparisons: counter.comparisons, ghosts: counter.ghosts };
}

function mergeSorted(
  left: readonly ScheduleEntry[],
  right: readonly ScheduleEntry[],
  counter: { comparisons: number },
): ScheduleEntry[] {
  const merged: ScheduleEntry[] = [];
  let first = 0;
  let second = 0;
  while (first < left.length && second < right.length) {
    counter.comparisons += 1;
    if (compareScheduleEntries(atEntry(left, first), atEntry(right, second)) <= 0) {
      merged.push(atEntry(left, first));
      first += 1;
    } else {
      merged.push(atEntry(right, second));
      second += 1;
    }
  }
  return [...merged, ...left.slice(first), ...right.slice(second)];
}

function mergeSort(
  entries: readonly ScheduleEntry[],
  counter: { comparisons: number },
): readonly ScheduleEntry[] {
  if (entries.length < 2) return entries;
  const middle = entries.length >>> 1;
  return mergeSorted(
    mergeSort(entries.slice(0, middle), counter),
    mergeSort(entries.slice(middle), counter),
    counter,
  );
}

/** Sorts a known batch once by the canonical key. */
export function runSorted(entries: readonly ScheduleEntry[]): SortResult {
  const counter: { comparisons: number } = { comparisons: 0 };
  const sorted = mergeSort(entries, counter);
  return { order: sorted.map(keyOf), comparisons: counter.comparisons };
}

/** Groups a known batch by instant and sorts the instants and each bucket. */
export function runGrid(entries: readonly ScheduleEntry[]): GridResult {
  const buckets = new Map<number, ScheduleEntry[]>();
  for (const entry of entries) {
    const bucket = buckets.get(entry.instant) ?? [];
    bucket.push(entry);
    buckets.set(entry.instant, bucket);
  }
  const counter: { comparisons: number } = { comparisons: 0 };
  const instants = [...buckets.keys()].sort((first, second) => first - second);
  const order: string[] = [];
  for (const instant of instants) {
    const bucket = buckets.get(instant) ?? [];
    for (const entry of mergeSort(bucket, counter)) order.push(keyOf(entry));
  }
  return { order, comparisons: counter.comparisons, buckets: buckets.size };
}

function staticOperations(entries: readonly ScheduleEntry[]): ScheduleOperation[] {
  return [...entries.map(addOf), ...pops(entries.length)];
}

function sparseOperations(count: number): ScheduleOperation[] {
  const operations: ScheduleOperation[] = [];
  for (let index = 0; index < count; index += 1) {
    operations.push(addOf(makeEntry(index, index * 1_000, index)));
    if (index >= SPARSE_WINDOW) operations.push(POP);
  }
  operations.push(...pops(Math.min(SPARSE_WINDOW, count)));
  return operations;
}

function simultaneousEntries(count: number): ScheduleEntry[] {
  return Array.from({ length: count }, (_, index) => makeEntry(index, 86_400, index, index % 4, 1));
}

function denseEntries(count: number): ScheduleEntry[] {
  return Array.from({ length: count }, (_, index) =>
    makeEntry(index, 1_000 + ((index * 37) % 256), index, index % 3, 1),
  );
}

function denseOperations(count: number): ScheduleOperation[] {
  const operations: ScheduleOperation[] = [];
  for (const [index, entry] of denseEntries(count).entries()) {
    operations.push(addOf(entry));
    if (index % 4 === 3) operations.push(POP);
  }
  const inLoop = Math.floor(count / 4);
  operations.push(...pops(count - inLoop));
  return operations;
}

function cancelledOperations(count: number): ScheduleOperation[] {
  const entries = denseEntries(count);
  const operations: ScheduleOperation[] = entries.map(addOf);
  for (const [index, entry] of entries.entries()) {
    if (index % 3 === 0) {
      operations.push({ kind: "CANCEL", entry });
    } else if (index % 5 === 0) {
      operations.push(addOf({ ...entry, revision: 2, instant: (entry.instant + 7) as Instant }));
    }
  }
  operations.push(...pops(count));
  return operations;
}

function knownBatch(count: number): readonly ScheduleEntry[] {
  return Array.from({ length: count }, (_, index) =>
    makeEntry(index, 2_000 + ((index * 37) % 128), index, index % 5, 1),
  );
}

function scenariosOf(size: number): readonly Scenario[] {
  return [
    { name: "sparse", operations: sparseOperations(size), batch: null },
    { name: "simultaneous", operations: staticOperations(simultaneousEntries(size)), batch: null },
    { name: "dense", operations: denseOperations(size), batch: null },
    { name: "cancelled", operations: cancelledOperations(size), batch: null },
    {
      name: "known-batch",
      operations: staticOperations(knownBatch(size)),
      batch: knownBatch(size),
    },
  ];
}

function comparisonOf(scenario: Scenario, size: number): ScenarioComparison {
  const linear = runLinear(scenario.operations);
  const heap = runHeap(scenario.operations);
  const sorted = scenario.batch === null ? null : runSorted(scenario.batch);
  const grid = scenario.batch === null ? null : runGrid(scenario.batch);
  const orders: (readonly string[])[] = [linear.order, heap.order];
  if (sorted !== null) orders.push(sorted.order);
  if (grid !== null) orders.push(grid.order);
  return {
    name: scenario.name,
    entries: size,
    linear,
    heap,
    sorted,
    grid,
    parity: orders.every((order) => isDeepStrictEqual(order, linear.order)),
  };
}

/** Runs every workload and returns the comparison rows without the orders. */
export function compareSchedules(size = DEFAULT_SIZE): readonly ScenarioComparison[] {
  return scenariosOf(size).map((scenario) => comparisonOf(scenario, size));
}

/** One named comparison row; an unknown name is a broken fixture. */
export function scenarioComparison(name: string, size = DEFAULT_SIZE): ScenarioComparison {
  const row = compareSchedules(size).find((item) => item.name === name);
  if (row === undefined) throw new Error(`unknown comparison scenario: ${name}`);
  return row;
}

function lineOf(row: ScenarioComparison): string {
  const sorted = row.sorted === null ? "-" : String(row.sorted.comparisons);
  const grid = row.grid === null ? "-" : String(row.grid.comparisons);
  return [
    row.name,
    `entries=${String(row.entries)}`,
    `linearScans=${String(row.linear.scans)}`,
    `linearComparisons=${String(row.linear.comparisons)}`,
    `heapComparisons=${String(row.heap.comparisons)}`,
    `heapGhosts=${String(row.heap.ghosts)}`,
    `sortedComparisons=${sorted}`,
    `gridComparisons=${grid}`,
    `parity=${String(row.parity)}`,
  ].join(" ");
}

/* v8 ignore start -- @preserve: command entry point, run by node scripts/eval/village-schedule.ts */
function main(): number {
  const rows = compareSchedules();
  for (const row of rows) console.log(lineOf(row));
  return rows.every((row) => row.parity) ? 0 : 1;
}

if (import.meta.main) process.exitCode = main();
/* v8 ignore stop -- @preserve */
