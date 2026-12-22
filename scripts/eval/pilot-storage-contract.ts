/** Measurement units shared by the VIL-03 local writer, fresh readers and reporting harness. */
import { z } from "zod";

/** A closed calendar cut with the full logical state and only its new journal entries. */
export interface PilotFrame {
  readonly day: number;
  readonly state: unknown;
  readonly journal: readonly unknown[];
}

export const FRAME_LIMIT = 32 * 1024 * 1024;
export const BLOCK_LIMIT = 512 * 1024;
export const INDEX_NAME = "index.json";
export const digest = z.string().regex(/^[a-f0-9]{16}$/);
export const anchorSchema = z.object({
  day: z.union([z.literal(181), z.literal(365)]),
  revision: z.int().min(1).max(2),
  root: digest,
  manifest: digest,
  stateHash: digest,
});

/** Immutable external commitments supplied to each reader, without any state or journal. */
export type PilotAnchor = z.infer<typeof anchorSchema>;

export const readSchema = z.strictObject({
  day: z.int().positive(),
  mode: z.enum(["cold", "warm"]),
  elapsedMs: z.number().nonnegative(),
  cpuMs: z.number().nonnegative(),
  readBytes: z.int().positive(),
  stateHash: digest,
  peakMiB: z.number().nonnegative(),
});

export type PilotRead = z.infer<typeof readSchema>;

/** Timed phases are exclusive. Engine time and restore time are measured separately. */
export function charges() {
  return {
    encodeMs: 0,
    snapshotMs: 0,
    digestMs: 0,
    compressMs: 0,
    verifyMs: 0,
    indexMs: 0,
    commitMs: 0,
    fsyncMs: 0,
  };
}

export type Charges = ReturnType<typeof charges>;

/** A monotonic duration in ms. No clock value enters a logical state or digest. */
export function elapsed(start: bigint) {
  return Number(process.hrtime.bigint() - start) / 1e6;
}

/** Time one synchronous phase without charging the surrounding collector twice. */
export function measured<T>(cost: Charges, phase: keyof Charges, effect: () => T): T {
  const started = process.hrtime.bigint();
  const value = effect();
  cost[phase] += elapsed(started);
  return value;
}

/** High-water RSS in MiB of one process since startup. */
export function peakMiB() {
  return process.resourceUsage().maxRSS / 1024;
}

/** Fail a measurement explicitly. No corrupt or partial cut may be reported as completed. */
export function storageFailure(code: string): never {
  throw new Error(
    `Erro: PILOT_STORAGE_${code} — Solução: preserve a tentativa e confira o ponto de gravação.`,
  );
}

export interface ArchiveSizes {
  readonly journalBytes: number;
  readonly snapshotBytes: number;
  readonly blockBytes: number;
  readonly manifestBytes: number;
  readonly indexBytes: number;
  readonly canonicalBytes: number;
  readonly compressedBytes: number;
  readonly writtenBytes: number;
  readonly physicalBytes: number;
}

export interface PublicationCost extends Charges, ArchiveSizes {
  readonly totalMs: number;
  readonly overheadMs: number;
  readonly peakDiskBytes: number;
}

/** Per-cut increments and cumulative campaign values, always measured in bytes or ms. */
export interface PilotPublication extends PublicationCost, PilotAnchor {
  readonly previousRoot: string;
  readonly blocks: number;
  readonly records: number;
  readonly cumulativeMs: number;
  readonly cumulativeCanonicalBytes: number;
  readonly cumulativePhysicalBytes: number;
  readonly cumulativeWrittenBytes: number;
}

export interface PilotArchive {
  readonly frames: readonly [PilotPublication, PilotPublication];
  readonly indexHash: string;
}

/** Total campaign publication costs plus two independent cold/warm pairs of restores. */
export interface PilotStorageMetrics extends PilotArchive, PublicationCost {
  readonly wallMs: number;
  readonly readerCpuMs: number;
  readonly peakMiB: number;
  readonly coldOldMs: number;
  readonly warmOldMs: number;
  readonly coldLatestMs: number;
  readonly warmLatestMs: number;
  readonly reads: readonly PilotRead[];
}
