/**
 * Preregistered independence control (BASE-05): runs the historical recording
 * and the golden continuation with a trap adapter, swapped fake narrators and a
 * passive observer, and compares the outbound trajectory with its return.
 */
import { readFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";

import {
  endSlice,
  engineInputSchema,
  loadPresets,
  parseSessionLog,
  serializeSessionLog,
  startSession,
  startSliceSession,
  type EngineInput,
  type Presets,
  type SessionLog,
} from "@ai-fantasy/engine";

import { createHarness, type Harness, type ObserverReport } from "./independence-harness.ts";
import {
  independenceManifestSchema,
  referenceMismatches,
  type IndependenceCase,
  type IndependenceManifest,
  type ObserverConfig,
  type ObserverMode,
  type SceneContinuationCase,
  type TrajectoryDifference,
  type TrajectorySignature,
} from "./independence-model.ts";
import {
  decorateLog,
  goldenMatches,
  playSlice,
  replayLog,
  roundTrip,
  sliceReceiptOf,
  unwrap,
  type SlicePlay,
} from "./independence-play.ts";
import { compareTrajectories, signatureOfSession } from "./independence-signature.ts";
import { openLegacySession, readLegacyGolden } from "./legacy-read.ts";
import { readLegacyReceipt } from "./legacy-verify.ts";
import { readScenes, type GoldenScene } from "./scenes.ts";

export {
  createHarness,
  createTrapPorts,
  withProviderKey,
  withoutProviderKey,
} from "./independence-harness.ts";
export { compareTrajectories } from "./independence-signature.ts";
export { referenceMismatches };
export type { Harness, ObserverReport, TrapPorts } from "./independence-harness.ts";
export type { TrajectorySignature } from "./independence-model.ts";

/** Inputs shared by every control case. */
export interface ManifestInput {
  readonly root: string;
  readonly manifest: IndependenceManifest;
  readonly presets: Presets;
}

/** Inputs of one control run, with its harness. */
export interface ControlInput extends ManifestInput {
  readonly harness: Harness;
}

/** Evidence of the historical recording case. */
export interface LegacyControlResult {
  readonly receiptMatches: boolean;
  readonly decoratedReceiptMatches: boolean;
  readonly baseline: TrajectorySignature;
  readonly decorated: TrajectorySignature;
  readonly differences: readonly TrajectoryDifference[];
  readonly portCalls: number;
  readonly narratorCalls: number;
  readonly narratorSwaps: number;
  readonly observer: ObserverReport;
}

/** Evidence of the programmed creation, evolution and return case. */
export interface SceneControlResult {
  readonly outbound: TrajectorySignature;
  readonly returned: TrajectorySignature;
  readonly differences: readonly TrajectoryDifference[];
  readonly goldenMatches: boolean;
  readonly portCalls: number;
  readonly narratorCalls: number;
  readonly narratorSwaps: number;
  readonly observer: ObserverReport;
}

/** What the caption attempts showed at each entry door. */
export interface CaptionEvidence {
  readonly extraFieldRejected: boolean;
  readonly captionKindRejected: boolean;
  readonly logCode: string;
  readonly legacyCode: string;
}

/** One row of the observer-mode and inspection-frequency matrix. */
export interface ObserverMatrixRow {
  readonly mode: ObserverMode;
  readonly frequency: number;
  readonly equal: boolean;
  readonly portCalls: number;
  readonly narratorCalls: number;
  readonly queries: number;
  readonly failures: number;
}

/** The observer matrix and its summary flags. */
export interface ObserverMatrix {
  readonly rows: readonly ObserverMatrixRow[];
  readonly allEqual: boolean;
  readonly maxPortCalls: number;
  readonly maxNarratorCalls: number;
  readonly readersInspected: boolean;
  readonly failuresOnlyWhenFailing: boolean;
  readonly frequencyChangesInspections: boolean;
}

interface OutboundScene {
  readonly first: SlicePlay;
  readonly second: SlicePlay;
  readonly outbound: TrajectorySignature;
}

interface ControlProfile {
  readonly legacy: LegacyControlResult;
  readonly scene: SceneControlResult;
}

interface RunWithHarness extends ControlProfile {
  readonly harness: Harness;
}

/** Reads and validates the preregistered manifest in eval/independence. */
export function readIndependenceManifest(root: string): IndependenceManifest {
  const raw: unknown = JSON.parse(
    readFileSync(resolve(root, "eval/independence/manifest.json"), "utf8"),
  );
  return independenceManifestSchema.parse(raw);
}

/** Loads the engine catalogs the control needs. */
export function loadIndependencePresets(): Presets {
  const loaded = loadPresets();
  if (!loaded.ok) {
    throw new Error(
      "Erro: os catálogos de presets não carregam — Solução: rode os testes do motor e corrija o catálogo.",
    );
  }
  return loaded.value;
}

function caseOf<K extends IndependenceCase["kind"]>(
  manifest: IndependenceManifest,
  kind: K,
): Extract<IndependenceCase, { readonly kind: K }> {
  const found = manifest.cases.find((entry) => entry.kind === kind);
  if (found === undefined) {
    throw new Error(
      `Erro: o caso ${kind} falta no manifesto de eval/independence — Solução: preserve o controle pré-registrado.`,
    );
  }
  return found as Extract<IndependenceCase, { readonly kind: K }>;
}

function sceneOf(path: string): GoldenScene {
  const id = basename(path, ".json");
  const scene = readScenes().find((entry) => entry.id === id);
  if (scene === undefined) {
    throw new Error(
      `Erro: a cena ${path} não está em eval/scenes — Solução: preserve a entrada do manifesto.`,
    );
  }
  return scene;
}

function nextOf(scene: GoldenScene): NonNullable<GoldenScene["next"]> {
  if (scene.next === undefined) {
    throw new Error(
      "Erro: o caso do manifesto exige continuação — Solução: use uma cena com intervalo e segunda fatia.",
    );
  }
  return scene.next;
}

function sceneMatches(entry: SceneContinuationCase, scene: GoldenScene): boolean {
  const next = scene.next;
  return (
    scene.setup.seeds.castSeed === entry.seeds.castSeed &&
    scene.setup.seeds.sceneSeed === entry.seeds.sceneSeed &&
    next !== undefined &&
    next.sceneSeed === entry.nextSceneSeed
  );
}

function firstPlayerAct(log: SessionLog): Extract<EngineInput, { kind: "PLAYER_ACT" }> | undefined {
  for (const entry of log.entries) {
    if (entry.kind === "step" && entry.input?.kind === "PLAYER_ACT") {
      return entry.input;
    }
  }
  return undefined;
}

function captionLog(log: SessionLog): SessionLog {
  const entries = log.entries.map((entry) =>
    entry.kind === "step" && entry.input?.kind === "PLAYER_ACT"
      ? {
          ...entry,
          input: {
            kind: "CAPTION",
            text: "legenda que tenta virar ação",
          } as unknown as EngineInput,
        }
      : entry,
  );
  return { header: log.header, entries };
}

/** Tries a caption as an action at the input schema, the log parser and the legacy reader. */
export function captionEvidence(input: ManifestInput): CaptionEvidence {
  const entry = caseOf(input.manifest, "legacy-session");
  const text = readFileSync(resolve(input.root, entry.fixture), "utf8");
  const log = unwrap(parseSessionLog(text), "gravação manual");
  const act = firstPlayerAct(log);
  if (act === undefined) {
    throw new Error(
      "Erro: a gravação não tem um ato do jogador — Solução: preserve o caso manual congelado.",
    );
  }
  const captioned = serializeSessionLog(captionLog(log));
  const parsed = parseSessionLog(captioned);
  const legacy = openLegacySession(input.presets, captioned);
  return {
    extraFieldRejected: !engineInputSchema.safeParse({ ...act, caption: "legenda" }).success,
    captionKindRejected: !engineInputSchema.safeParse({ kind: "CAPTION", text: "legenda" }).success,
    logCode: parsed.ok ? "ACCEPTED" : parsed.error.code,
    legacyCode: legacy.ok ? "ACCEPTED" : legacy.error.code,
  };
}

/**
 * Replays the frozen manual recording with the trap ports and swapped fake
 * narrators, then repeats it with added presentation, cache and narrator calls.
 */
export function runLegacyControl(input: ControlInput): LegacyControlResult {
  const entry = caseOf(input.manifest, "legacy-session");
  const text = readFileSync(resolve(input.root, entry.fixture), "utf8");
  const frozen = readLegacyReceipt(input.root, entry.id).receipt;
  const opened = unwrap(openLegacySession(input.presets, text), "leitura da gravação");
  const log = unwrap(parseSessionLog(text), "gravação manual");
  const baseline = replayLog(input.presets, log, input.harness, 0);
  const baselineSignature = signatureOfSession(baseline.session, baseline.hashes);
  const decoratedText = serializeSessionLog(decorateLog(log, "narrador falso e cache quente"));
  const decoratedReceipt = unwrap(
    openLegacySession(input.presets, decoratedText),
    "leitura da gravação decorada",
  );
  const decoratedPlay = replayLog(
    input.presets,
    unwrap(parseSessionLog(decoratedText), "gravação decorada"),
    input.harness,
    baseline.nextOpportunity,
  );
  const decorated = signatureOfSession(decoratedPlay.session, decoratedPlay.hashes);
  return {
    receiptMatches: isDeepStrictEqual(opened, frozen),
    decoratedReceiptMatches: isDeepStrictEqual(decoratedReceipt, frozen),
    baseline: baselineSignature,
    decorated,
    differences: compareTrajectories(baselineSignature, decorated),
    portCalls: input.harness.ports.calls.length,
    narratorCalls: input.harness.narrator.calls(),
    narratorSwaps: input.harness.narrator.swaps(),
    observer: input.harness.observer.report(),
  };
}

function outboundScene(
  input: ControlInput,
  scene: GoldenScene,
  next: NonNullable<GoldenScene["next"]>,
): OutboundScene {
  const firstOpened = unwrap(startSession(input.presets, scene.setup), "abertura da cena");
  const first = playSlice(input.presets, firstOpened, scene.script, input.harness, 0);
  const campaign = unwrap(endSlice(first.session.state, next.gap), "fim da primeira fatia");
  const secondOpened = unwrap(
    startSliceSession(input.presets, campaign, next.setup, next.sceneSeed),
    "abertura da continuação",
  );
  const second = playSlice(
    input.presets,
    secondOpened,
    next.script,
    input.harness,
    first.nextOpportunity,
  );
  return {
    first,
    second,
    outbound: signatureOfSession(second.session, [...first.hashes, ...second.hashes]),
  };
}

function returnedScene(
  input: ControlInput,
  next: NonNullable<GoldenScene["next"]>,
  first: SlicePlay,
): TrajectorySignature {
  const firstReturn = replayLog(
    input.presets,
    decorateLog(roundTrip(first.session.log), "legenda da volta"),
    input.harness,
    0,
  );
  const campaign = unwrap(
    endSlice(firstReturn.session.state, next.gap),
    "retorno da primeira fatia",
  );
  const opened = unwrap(
    startSliceSession(input.presets, campaign, next.setup, next.sceneSeed),
    "retorno da continuação",
  );
  const secondReturn = playSlice(
    input.presets,
    opened,
    next.script,
    input.harness,
    firstReturn.nextOpportunity,
  );
  const secondReplay = replayLog(
    input.presets,
    decorateLog(roundTrip(secondReturn.session.log), "legenda da volta"),
    input.harness,
    secondReturn.nextOpportunity,
  );
  return signatureOfSession(secondReplay.session, [...firstReturn.hashes, ...secondReplay.hashes]);
}

/**
 * Programmed creation of the golden scene, its evolution, the campaign gap and
 * the continuation; then the same trajectory is rebuilt from the recordings
 * with the shared signature comparison.
 */
export function runSceneControl(input: ControlInput): SceneControlResult {
  const entry = caseOf(input.manifest, "scene-continuation");
  const scene = sceneOf(entry.scene);
  if (!sceneMatches(entry, scene)) {
    throw new Error(
      "Erro: a cena não coincide com as sementes do manifesto — Solução: preserve as entradas pré-registradas.",
    );
  }
  const next = nextOf(scene);
  const run = outboundScene(input, scene, next);
  const returned = returnedScene(input, next, run.first);
  const golden = unwrap(
    readLegacyGolden(readFileSync(resolve(input.root, entry.golden), "utf8")),
    "ouro da cena",
  );
  return {
    outbound: run.outbound,
    returned,
    differences: compareTrajectories(run.outbound, returned),
    goldenMatches: goldenMatches(golden, [
      sliceReceiptOf(run.first.session, run.first.hashes),
      sliceReceiptOf(run.second.session, run.second.hashes),
    ]),
    portCalls: input.harness.ports.calls.length,
    narratorCalls: input.harness.narrator.calls(),
    narratorSwaps: input.harness.narrator.swaps(),
    observer: input.harness.observer.report(),
  };
}

function runControls(input: ManifestInput, config: ObserverConfig): RunWithHarness {
  const harness = createHarness(config);
  const control = { ...input, harness };
  return {
    harness,
    legacy: runLegacyControl(control),
    scene: runSceneControl(control),
  };
}

function sameTrajectory(baseline: ControlProfile, run: ControlProfile): boolean {
  return (
    compareTrajectories(baseline.legacy.baseline, run.legacy.baseline).length === 0 &&
    compareTrajectories(baseline.scene.outbound, run.scene.outbound).length === 0 &&
    compareTrajectories(baseline.scene.outbound, run.scene.returned).length === 0
  );
}

/** Runs the control for every observer mode and inspection frequency fixed in the manifest. */
export function runObserverMatrix(input: ManifestInput): ObserverMatrix {
  const baseline = runControls(input, { mode: "absent", frequency: 1 });
  const rows = input.manifest.controls.observer.modes.flatMap((mode) =>
    input.manifest.controls.observer.frequencies.map((frequency): ObserverMatrixRow => {
      const run = runControls(input, { mode, frequency });
      const report = run.harness.observer.report();
      return {
        mode,
        frequency,
        equal: sameTrajectory(baseline, run),
        portCalls: run.harness.ports.calls.length,
        narratorCalls: run.harness.narrator.calls(),
        queries: report.queries,
        failures: report.failures,
      };
    }),
  );
  const inspected = rows.filter(({ mode }) => mode !== "absent");
  return {
    rows,
    allEqual: rows.every(({ equal }) => equal),
    maxPortCalls: Math.max(0, ...rows.map(({ portCalls }) => portCalls)),
    maxNarratorCalls: Math.max(0, ...rows.map(({ narratorCalls }) => narratorCalls)),
    readersInspected: inspected.every(({ queries }) => queries > 0),
    failuresOnlyWhenFailing: rows.every(({ mode, failures }) =>
      mode === "failing" ? failures > 0 : failures === 0,
    ),
    frequencyChangesInspections: new Set(inspected.map(({ queries }) => queries)).size > 1,
  };
}
