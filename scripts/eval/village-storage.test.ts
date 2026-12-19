import { describe, expect, it } from "vitest";

import { buildStorageEvidence } from "./village-storage.ts";

describe("village storage size evidence (ARQ-03)", () => {
  it("given repetitive and variable payloads when measured then compressed requests shrink repetitive data and both keep the same uncompressed total", async () => {
    const report = await buildStorageEvidence({
      smallBlocks: 2,
      smallPayloadBytes: 1024,
      largeBlocks: 3,
      largePayloadBytes: 2048,
      sessionLimitBytes: 4096,
    });
    const repetitive = report.scenarios.find((row) => row.name === "repetitive");
    const variable = report.scenarios.find((row) => row.name === "variable");

    expect(repetitive?.payloadBytes).toBe(2048);
    expect(variable?.payloadBytes).toBe(2048);
    expect(repetitive?.requestBytes ?? 0).toBeLessThan(variable?.requestBytes ?? 0);
  });

  it("given a payload total above the configured limit when uploaded in blocks then the revision publishes and one oversized body is refused", async () => {
    const report = await buildStorageEvidence({
      smallBlocks: 1,
      smallPayloadBytes: 512,
      largeBlocks: 3,
      largePayloadBytes: 2048,
      sessionLimitBytes: 4096,
    });
    const large = report.scenarios.find((row) => row.name === "large-repetitive");

    expect({
      limit: report.sessionLimitBytes,
      total: large?.payloadBytes,
      publish: large?.publishStatus,
      oversized: report.oversizedSingle,
    }).toEqual({
      limit: 4096,
      total: 6144,
      publish: 200,
      oversized: { bytes: 4097, status: 413, code: "BODY_TOO_LARGE" },
    });
  });
});
