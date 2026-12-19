import { readFileSync } from "node:fs";

import { describe, expect, it } from "vitest";

import {
  hashState,
  parseVillageCheckpoint,
  parseVillageLogSegment,
  parseVillageManifest,
  restoreVillageCheckpoint,
  type VillageLogSegment,
} from "@ai-fantasy/engine";

import { checkCheckpointArtifacts } from "./village-checkpoints.ts";
import { buildCheckpointExample } from "./village-checkpoints-example.ts";
import { must } from "./village-checkpoints-scenario.ts";

const ROOT = new URL("../../eval/village/checkpoints/", import.meta.url);

function readJson(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, ROOT), "utf8")) as unknown;
}

describe("village checkpoint example archive (ARQ-02)", () => {
  it("given the synthetic campaign when comparing full reading and restores then every row agrees and the next draw is preserved", () => {
    const example = buildCheckpointExample();

    expect(example.rows.every((row) => row.parity)).toBe(true);
    expect(example.rows.every((row) => row.hash === example.rows[0]?.hash)).toBe(true);
    expect(hashState(example.continuedRestored)).toBe(hashState(example.continuedFull));
    expect(hashState(example.continuedPaused)).toBe(hashState(example.continuedFull));
    expect(example.continuedFull.transaction.draws.receipts).toHaveLength(2);
    expect(example.restored.state).toEqual(example.full.state);
    expect(example.pausedRestored.state).toEqual(example.full.state);
    expect(example.restored.replayedRecords).toBe(4);
    expect(example.pausedRestored.replayedRecords).toBe(2);
    expect(example.day15.transaction.draws.receipts).toHaveLength(1);
    expect(example.day15.transaction.reservations).toHaveLength(1);
    expect(example.day15.agenda.cancelled).toEqual([{ eventId: 4, revision: 1 }]);
    expect(example.day15.agenda.entries.map((entry) => entry.eventId)).toEqual([2, 3, 1, 8, 9]);
    expect(example.paused.paused).toBe(true);
    expect(example.paused.versions).toEqual(example.day15.versions);
  });

  it("given the published example files when checking them against the scenario then every artifact is current", async () => {
    await expect(checkCheckpointArtifacts(process.cwd())).resolves.toEqual([]);
  });

  it("given the example files from disk when parsing and restoring the day-15 checkpoint then the hash matches the full reading", () => {
    const example = buildCheckpointExample();
    const manifest = must(parseVillageManifest(readJson("manifest.json")));
    const day15 = must(parseVillageCheckpoint(readJson("checkpoint-day-15.json")));
    const paused = must(parseVillageCheckpoint(readJson("checkpoint-paused.json")));
    const segments: readonly VillageLogSegment[] = [
      must(parseVillageLogSegment(readJson("segments/000.json"))),
      must(parseVillageLogSegment(readJson("segments/001.json"))),
      must(parseVillageLogSegment(readJson("segments/002.json"))),
    ];

    const restored = must(restoreVillageCheckpoint({ manifest, checkpoint: day15, segments }));
    const pausedRestored = must(
      restoreVillageCheckpoint({ manifest, checkpoint: paused, segments }),
    );

    expect(manifest).toEqual(example.manifest);
    expect(day15).toEqual(example.day15);
    expect(paused).toEqual(example.paused);
    expect(segments).toEqual(example.segments);
    expect(restored.hash).toBe(example.full.hash);
    expect(pausedRestored.hash).toBe(example.full.hash);
  });
});
