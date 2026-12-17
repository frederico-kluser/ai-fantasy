/** The versioned gold contains symbolic decisions, draws, events and hashes. */
import type { PlayedSlice } from "./run.ts";

function linesOf({ session }: PlayedSlice, slice: number): object[] {
  const { kind, engineVersion, presetsVersion, worldHash, hash } = session.log.header;
  const symbolic = session.log.entries
    .filter((entry) => entry.kind !== "ai" && entry.step > 0)
    .map((entry) => ({ slice, ...entry }));
  return [{ slice, kind, engineVersion, presetsVersion, worldHash, hash }, ...symbolic];
}

/** One JSON object per line, without rendered prose, usage or wall-clock time. */
export function symbolicTranscript(slices: readonly PlayedSlice[]): string {
  return `${slices
    .flatMap(linesOf)
    .map((line) => JSON.stringify(line))
    .join("\n")}\n`;
}
