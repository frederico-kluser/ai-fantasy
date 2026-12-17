/** The validation metrics calculated from recorded observations (evaluation §2). */
import type { LogEntry } from "@ai-fantasy/engine";
import { z } from "zod";

import type { Evaluation } from "./ratings.ts";

const id = z.int().min(0);
const charge = z.object({ costUsd: z.number().nonnegative().nullable() });
const reading = z.object({
  kind: z.literal("PLAYER_LINE_READ"),
  readingId: id,
  record: charge.nullable(),
});
const application = z.object({
  kind: z.literal("PLAYER_LINE_APPLIED"),
  readingId: id,
  mode: z.enum(["DIRECT", "CONFIRMED", "CORRECTED", "MENU"]),
});
const render = z.object({
  kind: z.literal("TEXT_RENDER"),
  displayLatencyMs: z.number().nonnegative(),
  attempts: z.array(charge),
  possibleInventedFact: z.boolean(),
});
const measurement = z.discriminatedUnion("kind", [reading, application, render]);

/** The ratings and observable activity for one slice. */
export interface SceneTelemetry {
  readonly ratings: Evaluation;
  readonly playerReads: number;
  readonly readsWithoutCorrection: number;
  readonly displayTimesMs: readonly number[];
  readonly chargedUsd: number;
  readonly unknownCharges: number;
  readonly flaggedFacts: number;
}

interface Observations {
  readonly read: Set<number>;
  readonly applied: Set<number>;
  readonly displayTimesMs: number[];
  readonly charges: (number | null)[];
  flaggedFacts: number;
}

function collect(trace: Observations, call: unknown): void {
  const value = measurement.safeParse(call).data;
  switch (value?.kind) {
    case "PLAYER_LINE_READ":
      trace.read.add(value.readingId);
      if (value.record !== null) trace.charges.push(value.record.costUsd);
      break;
    case "PLAYER_LINE_APPLIED":
      if (value.mode === "DIRECT" || value.mode === "CONFIRMED") trace.applied.add(value.readingId);
      break;
    case "TEXT_RENDER":
      trace.displayTimesMs.push(value.displayLatencyMs);
      trace.charges.push(...value.attempts.map(({ costUsd }) => costUsd));
      trace.flaggedFacts += Number(value.possibleInventedFact);
      break;
    default: {
      const usage = charge.safeParse(call);
      if (usage.success) trace.charges.push(usage.data.costUsd);
    }
  }
}

/** Extracts only the typed metrics, leaving presentation text out of the aggregate. */
export function sceneTelemetry(entries: readonly LogEntry[], ratings: Evaluation): SceneTelemetry {
  const trace: Observations = {
    read: new Set<number>(),
    applied: new Set<number>(),
    displayTimesMs: [],
    charges: [],
    flaggedFacts: 0,
  };
  for (const entry of entries) {
    if (entry.kind === "ai") collect(trace, entry.call);
  }
  return {
    ratings,
    playerReads: trace.read.size,
    readsWithoutCorrection: [...trace.read].filter((index) => trace.applied.has(index)).length,
    displayTimesMs: trace.displayTimesMs,
    chargedUsd: sum(trace.charges.map((cost) => cost ?? 0)),
    unknownCharges: trace.charges.filter((cost) => cost === null).length,
    flaggedFacts: trace.flaggedFacts,
  };
}

/** Measurements aggregated over one or more slices, with missing samples left blank. */
export interface EvaluationTotals {
  readonly slices: number;
  readonly ratedLines: number;
  readonly natural: number | null;
  readonly human: number | null;
  readonly coherence: number | null;
  readonly markedInventions: number | null;
  readonly flaggedFacts: number;
  readonly somAccuracy: number | null;
  readonly p95Ms: number | null;
  readonly totalUsd: number;
  readonly averageUsd: number | null;
  readonly maxUsd: number | null;
  readonly unknownCharges: number;
  readonly interest: number | null;
  readonly consequences: number | null;
}

function sum(values: readonly number[]): number {
  return values.reduce((total, value) => total + value, 0);
}

function ratio(numerator: number, denominator: number): number | null {
  return denominator === 0 ? null : numerator / denominator;
}

function average(values: readonly number[]): number | null {
  return ratio(sum(values), values.length);
}

function percentile95(values: readonly number[]): number | null {
  const sorted = [...values].sort((left, right) => left - right);
  return sorted[Math.ceil(sorted.length * 0.95) - 1] ?? null;
}

/** Computes metrics from their observations, preserving the weight of each rated line. */
export function summarize(slices: readonly SceneTelemetry[]): EvaluationTotals {
  const lines = slices.flatMap(({ ratings }) => ratings.lines);
  const ratedScenes = slices.flatMap(({ ratings }) =>
    ratings.scene === null ? [] : [ratings.scene],
  );
  const sliceCosts = slices.map(({ chargedUsd }) => chargedUsd);
  const totalUsd = sum(sliceCosts);
  return {
    slices: slices.length,
    ratedLines: lines.length,
    natural: average(lines.map(({ natural }) => natural)),
    human: average(lines.map(({ human }) => human)),
    coherence: ratio(lines.filter(({ coherent }) => coherent).length, lines.length),
    markedInventions: lines.length === 0 ? null : lines.filter(({ invented }) => invented).length,
    flaggedFacts: sum(slices.map(({ flaggedFacts }) => flaggedFacts)),
    somAccuracy: ratio(
      sum(slices.map(({ readsWithoutCorrection }) => readsWithoutCorrection)),
      sum(slices.map(({ playerReads }) => playerReads)),
    ),
    p95Ms: percentile95(slices.flatMap(({ displayTimesMs }) => displayTimesMs)),
    totalUsd,
    averageUsd: ratio(totalUsd, slices.length),
    maxUsd:
      slices.length === 0 ? null : sliceCosts.reduce((highest, cost) => Math.max(highest, cost), 0),
    unknownCharges: sum(slices.map(({ unknownCharges }) => unknownCharges)),
    interest: average(ratedScenes.map(({ interest }) => interest)),
    consequences: average(ratedScenes.map(({ consequences }) => consequences)),
  };
}
