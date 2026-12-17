import { describe, expect, it } from "vitest";

import { sceneTelemetry, summarize, type SceneTelemetry } from "./metrics.ts";
import { blankRatings } from "./ratings.ts";

function scene(overrides: Partial<SceneTelemetry> = {}): SceneTelemetry {
  return {
    ratings: blankRatings(),
    playerReads: 0,
    readsWithoutCorrection: 0,
    displayTimesMs: [],
    chargedUsd: 0,
    unknownCharges: 0,
    flaggedFacts: 0,
    ...overrides,
  };
}

describe("validation metrics", () => {
  it("given unreviewed slices when combining them then the human invention count stays blank", () => {
    expect(summarize([scene()]).markedInventions).toBeNull();
  });

  it("given different costs when combining slices then the panel keeps the highest per-slice cost", () => {
    const totals = summarize([scene({ chargedUsd: 0.03 }), scene({ chargedUsd: 0.01 })]);

    expect(totals.maxUsd).toBe(0.03);
  });

  it("given ten typed lines with one correction when combining slices then SOM accuracy is 90 percent", () => {
    const totals = summarize([
      scene({ playerReads: 3, readsWithoutCorrection: 2 }),
      scene({ playerReads: 7, readsWithoutCorrection: 7 }),
    ]);
    expect(totals.somAccuracy).toBe(0.9);
  });

  it("given twenty unsorted latencies when calculating p95 then the nineteenth ranked value is used", () => {
    const totals = summarize([
      scene({
        displayTimesMs: [9900, 50, 2, 8, 80, 5, 30, 60, 20, 1, 9, 10, 3, 6, 40, 4, 100, 90, 7, 70],
      }),
    ]);
    expect(totals.p95Ms).toBe(100);
  });

  it("given a correction record and a failed reading when parsing telemetry then both are counted once", () => {
    const telemetry = sceneTelemetry(
      [
        { kind: "ai", step: 0, role: "systemOne", call: { costUsd: 0.25 } },
        {
          kind: "ai",
          step: 1,
          role: "systemOne",
          call: { kind: "PLAYER_LINE_READ", readingId: 2, record: { costUsd: 0.125 } },
        },
        {
          kind: "ai",
          step: 2,
          role: "systemOne",
          call: { kind: "PLAYER_LINE_APPLIED", readingId: 2, mode: "CORRECTED" },
        },
        {
          kind: "ai",
          step: 3,
          role: "systemOne",
          call: { kind: "PLAYER_LINE_READ", readingId: 3, record: null },
        },
        {
          kind: "ai",
          step: 3,
          role: "textModel",
          call: {
            kind: "TEXT_RENDER",
            displayLatencyMs: 50,
            possibleInventedFact: true,
            attempts: [{ costUsd: 0.5 }, { costUsd: null }],
          },
        },
      ],
      blankRatings(),
    );

    expect(telemetry).toMatchObject({
      playerReads: 2,
      readsWithoutCorrection: 0,
      chargedUsd: 0.875,
      unknownCharges: 1,
      flaggedFacts: 1,
      displayTimesMs: [50],
    });
  });
});
