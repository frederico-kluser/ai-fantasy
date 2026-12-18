import type { DecisionCall, RenderRequest } from "@ai-fantasy/ai";
import { describe, expect, it } from "vitest";

import {
  captionEvidence,
  compareTrajectories,
  createHarness,
  createTrapPorts,
  loadIndependencePresets,
  readIndependenceManifest,
  referenceMismatches,
  runLegacyControl,
  runObserverMatrix,
  runSceneControl,
  withProviderKey,
  withoutProviderKey,
} from "./independence-control.ts";
import {
  campaignInputMap,
  findForbiddenDependencies,
  readSimulationSources,
} from "./independence-scan.ts";
import { verifyLegacyReference } from "./legacy-verify.ts";

const ROOT = process.cwd();
const manifest = readIndependenceManifest(ROOT);
const presets = loadIndependencePresets();

const SOM_CALL: DecisionCall = {
  state: "teste",
  questions: { q: { type: "noul", instructions: "Responda sim ou não." } },
};
const TEXT_REQUEST: RenderRequest = { system: "Sistema", package: { kind: "teste" } };

function file(path: string, source: string) {
  return { path, source };
}

describe("simulation independence boundary (BASE-05)", () => {
  it("given the repository simulation sources when scanning imports then no AI, prose or cache dependency is found", () => {
    expect(findForbiddenDependencies(readSimulationSources(ROOT))).toEqual([]);
  });

  it("given the engine maps when reading them then only typed steps are causal and narration is passive", () => {
    expect(campaignInputMap()).toStrictEqual({
      header: {
        causal: ["setup"],
        presentation: ["presentation"],
        refused: ["cache", "prose", "narration", "caption", "legenda"],
      },
      entries: {
        causal: ["step"],
        record: ["draw", "event"],
        presentation: ["ai"],
        refused: ["cache", "prose", "narration", "caption", "legenda"],
      },
      inputs: ["PLAYER_ACT", "TAKE_TURN", "SET_CONTROL", "FORCE_DRAW", "SET_DRAW_MODE"],
    });
  });

  it("given a simulation source importing the AI ports when scanning then the forbidden dependency is reported", () => {
    const violations = findForbiddenDependencies([
      file(
        "packages/engine/src/future/cycle.ts",
        'import type { SystemOnePort } from "@ai-fantasy/ai";',
      ),
    ]);

    expect(violations).toEqual([
      {
        file: "packages/engine/src/future/cycle.ts",
        specifier: "@ai-fantasy/ai",
        reason: "the simulation core may not import the AI ports or adapters",
      },
    ]);
  });

  it("given simulation sources consuming prose, cache, app packages or builtins when scanning then each dependency is reported", () => {
    const violations = findForbiddenDependencies([
      file("packages/engine/src/future/a.ts", 'import { read } from "./presentation-cache.ts";'),
      file("packages/engine/src/future/b.ts", 'import { buildApp } from "@ai-fantasy/server";'),
      file("packages/engine/src/future/c.ts", 'import { readFileSync } from "node:fs";'),
      file("packages/engine/src/future/d.ts", 'import { x } from "../../../ai/src/ports.ts";'),
    ]);

    expect(violations.map(({ specifier, reason }) => ({ specifier, reason }))).toStrictEqual([
      {
        specifier: "./presentation-cache.ts",
        reason: "the simulation core may not import narration, presentation or cache",
      },
      {
        specifier: "@ai-fantasy/server",
        reason: "the simulation core may not import application or UI packages",
      },
      {
        specifier: "node:fs",
        reason: "the simulation core may not import Node.js built-ins",
      },
      {
        specifier: "../../../ai/src/ports.ts",
        reason: "the simulation core may not reach outside packages/engine",
      },
    ]);
  });

  it("given the trap SOM adapter when consulted then it records the call and fails", () => {
    const ports = createTrapPorts();

    expect(() => ports.systemOne.decide(SOM_CALL)).toThrow(
      "Erro: o adaptador de controle foi consultado",
    );
    expect(ports.calls).toEqual([{ role: "systemOne", request: SOM_CALL }]);
  });

  it("given the trap text adapter when consulted then it records the request and fails", () => {
    const ports = createTrapPorts();

    expect(() => ports.textModel.renderLine(TEXT_REQUEST)).toThrow(
      "Erro: o adaptador de controle foi consultado",
    );
    expect(ports.calls).toEqual([{ role: "textModel", request: TEXT_REQUEST }]);
  });
});

describe("preregistered control and comparison (BASE-05)", () => {
  it("given the independence manifest when reading it then inputs, seeds, versions, controls and metrics are fixed", () => {
    expect(referenceMismatches(manifest)).toEqual([]);
    expect(manifest.reference).toStrictEqual({
      name: "Hermeneutic Core — modalidade de conversa",
      revision: "1c1a951",
      engineVersion: "0.12.0",
      presetsVersion: "0.1.0",
      sessionFormatVersion: 1,
      campaignFormatVersion: 1,
      presentationFormatVersion: 1,
      streams: [
        "generation",
        "setup",
        "turn",
        "choice",
        "signal",
        "perception",
        "resolution",
        "leave",
      ],
      clock: { tickSeconds: 5 },
    });
    expect(manifest.cases).toStrictEqual([
      {
        id: "manual",
        kind: "legacy-session",
        fixture: "packages/engine/test/replay/fixtures/three-characters.session.jsonl",
        receipt: "eval/legacy/receipts/manual.json",
        seeds: { castSeed: 11, sceneSeed: 23 },
      },
      {
        id: "scene-05",
        kind: "scene-continuation",
        scene: "eval/scenes/05-tres-dias-fora.json",
        golden: "eval/golden/05-tres-dias-fora.golden.jsonl",
        seeds: { castSeed: 11, sceneSeed: 23 },
        nextSceneSeed: 66,
      },
    ]);
    expect(manifest.controls).toStrictEqual({
      modelPorts: "fail-if-consulted",
      narrator: "swap-fakes-during-replay",
      caption: "reject-as-action",
      providerKey: ["absent", "imposed"],
      observer: { modes: ["absent", "active", "failing"], frequencies: [1, 2, 3] },
    });
    expect(manifest.metrics).toStrictEqual({
      modelCalls: {
        expected: 0,
        scope: ["creation", "evolution", "reproduction", "write"],
      },
      comparison: { hashes: "exact", logicalAgenda: "exact", nextDraw: "exact" },
      legacyRecordings: "accepted",
      forbiddenDependency: "detected",
    });
  });

  it("given a manifest with another engine version when checking the reference then the version is reported", () => {
    expect(
      referenceMismatches({
        ...manifest,
        reference: { ...manifest.reference, engineVersion: "9.9.9" },
      }),
    ).toEqual(["engineVersion"]);
  });

  it("given trajectories differing in hashes, agenda or next draw when comparing then each field is reported", () => {
    const base = { hashes: ["a"], agenda: '{"a":1}', nextDraw: '{"b":2}' };

    expect(
      compareTrajectories(base, { ...base, hashes: ["b"] }).map(({ field }) => field),
    ).toStrictEqual(["hashes"]);
    expect(
      compareTrajectories(base, { ...base, agenda: '{"a":2}' }).map(({ field }) => field),
    ).toStrictEqual(["agenda"]);
    expect(
      compareTrajectories(base, { ...base, nextDraw: '{"b":3}' }).map(({ field }) => field),
    ).toStrictEqual(["nextDraw"]);
  });

  it("given the frozen manual recording when replaying with trap ports and swapped fake narrators then the receipt repeats with zero model calls", () => {
    const evidence = runLegacyControl({
      root: ROOT,
      manifest,
      presets,
      harness: createHarness({ mode: "active", frequency: 1 }),
    });

    expect(evidence.receiptMatches).toBe(true);
    expect(evidence.portCalls).toBe(0);
    expect(evidence.narratorCalls).toBe(0);
    expect(evidence.narratorSwaps).toBeGreaterThan(0);
  });

  it("given a recording with changed presentation, cache and narrator calls when replaying then the decorated receipt and trajectory repeat", () => {
    const evidence = runLegacyControl({
      root: ROOT,
      manifest,
      presets,
      harness: createHarness({ mode: "active", frequency: 1 }),
    });

    expect(evidence.decoratedReceiptMatches).toBe(true);
    expect(evidence.differences).toEqual([]);
  });

  it("given a caption offered as an action when validating the input and reading the log then both doors refuse it", () => {
    expect(captionEvidence({ root: ROOT, manifest, presets })).toStrictEqual({
      extraFieldRejected: true,
      captionKindRejected: true,
      logCode: "MALFORMED_LINE",
      legacyCode: "MALFORMED_LINE",
    });
  });

  it("given the golden scene without a provider key when creating, evolving and returning then the same hashes repeat with zero model calls", () => {
    const evidence = withoutProviderKey(() =>
      runSceneControl({
        root: ROOT,
        manifest,
        presets,
        harness: createHarness({ mode: "active", frequency: 1 }),
      }),
    );

    expect(evidence.goldenMatches).toBe(true);
    expect(evidence.differences).toEqual([]);
    expect(evidence.portCalls).toBe(0);
    expect(evidence.narratorCalls).toBe(0);
    expect(evidence.narratorSwaps).toBeGreaterThan(0);
  });

  it("given a provider key imposed on advance and replay when repeating the scene control then both trajectories stay equal", () => {
    const without = withoutProviderKey(() =>
      runSceneControl({
        root: ROOT,
        manifest,
        presets,
        harness: createHarness({ mode: "active", frequency: 1 }),
      }),
    );
    const withKey = withProviderKey("sentinel-provider-key", () =>
      runSceneControl({
        root: ROOT,
        manifest,
        presets,
        harness: createHarness({ mode: "active", frequency: 1 }),
      }),
    );

    expect(compareTrajectories(without.outbound, withKey.outbound)).toEqual([]);
    expect(compareTrajectories(without.returned, withKey.returned)).toEqual([]);
    expect(withKey.portCalls).toBe(0);
  });

  it("given the observer absent, active or failing at each inspection frequency when running the control then hashes, agenda and next draw stay equal", () => {
    const matrix = runObserverMatrix({ root: ROOT, manifest, presets });

    expect(matrix.allEqual).toBe(true);
    expect(matrix.maxPortCalls).toBe(0);
    expect(matrix.maxNarratorCalls).toBe(0);
    expect(matrix.readersInspected).toBe(true);
    expect(matrix.failuresOnlyWhenFailing).toBe(true);
    expect(matrix.frequencyChangesInspections).toBe(true);
    expect(matrix.rows).toHaveLength(
      manifest.controls.observer.modes.length * manifest.controls.observer.frequencies.length,
    );
  });

  it("given the frozen conversation reference when verifying it then every supported recording and golden transcript still repeats", () => {
    expect(verifyLegacyReference(ROOT)).toStrictEqual({
      ok: true,
      cases: 5,
      goldenFiles: 20,
      inventoryFiles: 53,
      diagnostics: [],
    });
  });
});
