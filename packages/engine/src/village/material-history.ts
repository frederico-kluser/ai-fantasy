/** Place, item and opportunity history from one resident's chronological receipts. */
import { parseVillageArchive } from "./archive-schema.ts";
import type { Instant } from "./calendar.ts";
import { readSignal, readTarget, type Reader } from "./material-evidence.ts";
import type {
  Alias,
  MaterialInput,
  Memory,
  Residence,
  Signal,
  Target,
  VillageMaterialContext,
} from "./material-schema.ts";

function compare(a: Alias, b: Alias) {
  return a.at - b.at || a.alias - b.alias;
}

function atCut(request: MaterialInput, at: Instant) {
  const signals = request.signals.filter((row) => row.at <= at).sort(compare);
  const offers = request.offers.filter((row) => row.at <= at).sort(compare);
  const seen = request.values.experiences.filter((row) => row.at <= at);
  const ids = [...signals, ...offers, ...seen].map((row) => row.alias);
  for (const offer of offers) {
    if (offer.features !== null) ids.push(offer.features);
  }
  return new Set(ids).size === ids.length ? { signals, offers } : null;
}

/** The home known when an offer arrived. Subsequent changes cannot rewrite this reference. */
export function originalHome(signals: readonly Signal[], target: Target) {
  return signals.findLast(
    (row): row is Residence => row.kind === "HOME" && compare(row, target) < 0,
  );
}

function applicable(signals: readonly Signal[], target: Target) {
  const residence = originalHome(signals, target);
  if (!residence) return false;
  if (target.kind === "LEAVE") return residence.home === target.target;
  if (target.kind !== "ACQUIRE") return true;
  const last = signals.findLast(
    (row) => row.kind === "ITEM" && row.item === target.target && compare(row, target) < 0,
  );
  return last?.kind === "ITEM" && !last.owned;
}

function supported(signals: readonly Signal[], targets: readonly Target[]) {
  let current: Residence | undefined;
  for (const row of signals) {
    if (row.kind === "HOME") current = row;
    if (row.kind === "FEAR" && current?.home !== row.home) return false;
    if (
      row.kind === "WITHDRAW" &&
      !targets.some((goal) => goal.alias === row.offer && row.at > goal.at)
    )
      return false;
  }
  return true;
}

function memory(signals: Signal[], targets: Target[]): Memory | null {
  const current = signals.findLast((row) => row.kind === "HOME");
  if (!current || !supported(signals, targets)) return null;
  const recent = signals.findLast((row) => row.kind === "FEAR");
  const fear = recent && compare(recent, current) > 0 ? recent : null;
  const reference = signals.findLast((row) => row.kind === "PEER") ?? null;
  const credit = signals.findLast((row) => row.kind === "CREDIT") ?? null;
  return { signals, targets, current, fear, reference, credit };
}

/** Validate evidence against its original personal cut, excluding future observations. */
export function materialHistory(
  context: VillageMaterialContext,
  request: MaterialInput,
  at: Instant,
) {
  const archive = parseVillageArchive(context.archive);
  const rows = atCut(request, at);
  if (!archive.ok || !rows) return null;
  const { resident, currency } = context.routine;
  if ([...rows.signals, ...rows.offers].some((row) => row.at < context.formation.since))
    return null;
  const reader: Reader = { archive: archive.value, resident, currency };
  const signals: Signal[] = [];
  const targets: Target[] = [];
  for (const row of rows.signals) {
    const signal = readSignal(reader, row);
    if (!signal) return null;
    signals.push(signal);
  }
  for (const row of rows.offers) {
    const target = readTarget(reader, row);
    if (!target || !applicable(signals, target)) return null;
    targets.push(target);
  }
  return memory(signals, targets);
}

function met(target: Target, observed: Residence, reference: number) {
  if (target.kind === "LEAVE" && target.features === null) return target.target !== observed.home;
  const goal = target.features;
  if (!goal || goal.home !== observed.home || goal.tenure !== observed.tenure) return false;
  return (
    observed.privacy >= goal.privacy &&
    observed.stability >= goal.stability &&
    observed.autonomy >= goal.autonomy &&
    observed.prestige >= Math.min(reference, goal.prestige)
  );
}

function fulfilled(target: Target, signal: Signal, reference: number) {
  if (signal.kind === "HOME") return met(target, signal, reference);
  return (
    target.kind === "ACQUIRE" &&
    signal.kind === "ITEM" &&
    signal.item === target.target &&
    signal.owned
  );
}

/** Earliest later proof is terminal, including when the resident subsequently sells or moves. */
export function conclusion(target: Target, history: Memory) {
  let reference = 0;
  for (const signal of history.signals) {
    if (signal.kind === "PEER") reference = signal.standard;
    const { alias, at } = signal;
    if (at <= target.at) continue;
    if (signal.kind === "WITHDRAW" && signal.offer === target.alias)
      return { alias, at, reason: signal.reason };
    if (fulfilled(target, signal, reference)) return { alias, at, reason: null };
  }
  return null;
}
