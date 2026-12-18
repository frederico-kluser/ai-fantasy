/** Passive readers for the frozen conversation reference (BASE-02). */
import { readFileSync } from "node:fs";

import {
  continuationSetupSchema,
  createRngState,
  ENGINE_VERSION,
  err,
  fork,
  ok,
  parseSessionLog,
  PRESETS_VERSION,
  replay,
  SESSION_FORMAT_VERSION,
  sceneSetupSchema,
  stepsOf,
  type Ok,
  type Presets,
  type ReplayError,
  type Result,
  type RngSeeds,
  type RngState,
  type Session,
  type SessionHeader,
  type SessionLog,
  type StreamName,
} from "@ai-fantasy/engine";
import { z } from "zod";

import {
  legacyGoldenReceiptSchema,
  legacySessionReceiptSchema,
  type LegacyDiagnostic,
  type LegacyGoldenReceipt,
  type LegacySessionReceipt,
} from "./legacy-model.ts";

type Command = LegacySessionReceipt["typedCommands"][number];

const formatProbe = z.looseObject({ kind: z.literal("header"), formatVersion: z.int() });

function malformed(line: number, message: string): LegacyDiagnostic {
  return { code: "MALFORMED_LINE", message: `line ${String(line)}: ${message}` };
}

function streamCopies(streams: RngState["streams"]): Record<StreamName, number[]> {
  return {
    generation: [...streams.generation],
    setup: [...streams.setup],
    turn: [...streams.turn],
    choice: [...streams.choice],
    signal: [...streams.signal],
    perception: [...streams.perception],
    resolution: [...streams.resolution],
    leave: [...streams.leave],
  };
}

function seedsOf(header: SessionHeader): RngSeeds {
  if (header.setup["kind"] === "CONTINUATION") {
    const setup = continuationSetupSchema.parse(header.setup);
    return { castSeed: setup.campaign.castSeed, sceneSeed: setup.sceneSeed };
  }
  return sceneSetupSchema.shape.seeds.parse(header.setup["seeds"]);
}

function declaredFormat(text: string): Result<number, LegacyDiagnostic> {
  const first = text.split("\n")[0] ?? "";
  let raw: unknown;
  try {
    raw = JSON.parse(first);
  } catch {
    return err(malformed(1, "not a JSON value"));
  }
  const parsed = formatProbe.safeParse(raw);
  if (!parsed.success) {
    return err(malformed(1, parsed.error.issues[0]?.message ?? "invalid header"));
  }
  return ok(parsed.data.formatVersion);
}

function versionDiagnostic(
  error: Extract<ReplayError, { code: "ENGINE_VERSION" | "PRESETS_VERSION" }>,
): LegacyDiagnostic {
  const what = error.code === "ENGINE_VERSION" ? "motor" : "presets";
  return {
    code: error.code,
    message: `Erro: ${what} ${error.recorded} não suportado por ${error.current} — Solução: preserve o original e use o leitor da versão gravada.`,
    recorded: error.recorded,
    current: error.current,
  };
}

function mismatchDiagnostic(
  error: Extract<ReplayError, { code: "WORLD_MISMATCH" | "HASH_MISMATCH" }>,
): LegacyDiagnostic {
  if (error.code === "WORLD_MISMATCH") {
    return {
      code: error.code,
      message:
        "Erro: o mundo aberto tem outro hash — Solução: preserve a gravação e confira as sementes e o setup.",
      expected: error.expected,
      actual: error.actual,
    };
  }
  return {
    code: error.code,
    message: `Erro: o hash divergiu no passo ${String(error.step)} — Solução: preserve a gravação e identifique a primeira entrada divergente.`,
    step: error.step,
    expected: error.expected,
    actual: error.actual,
  };
}

function otherReplayDiagnostic(
  error: Extract<ReplayError, { code: "SETUP_REJECTED" | "STEP_REJECTED" | "STEP_OUT_OF_RANGE" }>,
): LegacyDiagnostic {
  switch (error.code) {
    case "SETUP_REJECTED":
      return {
        code: error.code,
        message:
          "Erro: o motor recusou a configuração da gravação — Solução: preserve o original e confira o setup.",
      };
    case "STEP_REJECTED":
      return {
        code: error.code,
        message: `Erro: o motor recusou a entrada do passo ${String(error.step)} — Solução: preserve o original e confira a entrada.`,
        step: error.step,
      };
    case "STEP_OUT_OF_RANGE":
      return {
        code: error.code,
        message: `Erro: passo ${String(error.step)} fora de 0..${String(error.steps)} — Solução: escolha um passo da gravação.`,
        step: error.step,
      };
  }
}

function replayDiagnostic(error: ReplayError): LegacyDiagnostic {
  switch (error.code) {
    case "ENGINE_VERSION":
    case "PRESETS_VERSION":
      return versionDiagnostic(error);
    case "WORLD_MISMATCH":
    case "HASH_MISMATCH":
      return mismatchDiagnostic(error);
    default:
      return otherReplayDiagnostic(error);
  }
}

function commandsOf(
  presets: Presets,
  log: SessionLog,
): Result<readonly Command[], LegacyDiagnostic> {
  const commands: Command[] = [];
  for (const entry of log.entries) {
    if (entry.kind !== "step") {
      continue;
    }
    const prefix = fork(presets, log, entry.step);
    if (!prefix.ok) {
      return err(replayDiagnostic(prefix.error));
    }
    commands.push({ step: entry.step, input: entry.input, tick: prefix.value.state.tick });
  }
  return ok(commands);
}

function sessionReceipt(
  log: SessionLog,
  state: Session["state"],
  seeds: RngSeeds,
  commands: readonly Command[],
): LegacySessionReceipt {
  const stepHashes = log.entries.flatMap((entry) => (entry.kind === "step" ? [entry.hash] : []));
  return legacySessionReceiptSchema.parse({
    version: {
      formatVersion: log.header.formatVersion,
      engineVersion: log.header.engineVersion,
      presetsVersion: log.header.presetsVersion,
    },
    seeds,
    steps: stepsOf(log),
    finalTick: state.tick,
    typedCommands: commands,
    streams: {
      initial: streamCopies(createRngState(seeds).streams),
      final: streamCopies(state.rng.streams),
    },
    receipts: {
      headerHash: log.header.hash,
      worldHash: log.header.worldHash,
      stepHashes,
      finalHash: stepHashes.at(-1) ?? log.header.hash,
      privateCopies: state.characters.map(({ id, memories }) => ({ id, memories })),
      commitments: state.characters.map(({ id, commitments }) => ({
        id,
        commitments: commitments ?? [],
      })),
    },
  });
}

function receiptOf(
  presets: Presets,
  log: SessionLog,
  replayed: Ok<Session>,
): Result<LegacySessionReceipt, LegacyDiagnostic> {
  const commands = commandsOf(presets, log);
  if (!commands.ok) {
    return commands;
  }
  const seeds = seedsOf(log.header);
  return ok(sessionReceipt(log, replayed.value.state, seeds, commands.value));
}

/**
 * Replays a recorded session through the frozen reader. The format, engine and
 * presets versions are checked before replay; the original file is never written.
 */
export function openLegacySession(
  presets: Presets,
  text: string,
): Result<LegacySessionReceipt, LegacyDiagnostic> {
  const format = declaredFormat(text);
  if (!format.ok) {
    return format;
  }
  if (format.value !== SESSION_FORMAT_VERSION) {
    return err({
      code: "FORMAT_VERSION",
      message: `Erro: formato ${String(format.value)} não suportado (esperado ${String(SESSION_FORMAT_VERSION)}) — Solução: preserve o arquivo e use o leitor da versão gravada.`,
      recorded: format.value,
      current: SESSION_FORMAT_VERSION,
    });
  }
  const parsed = parseSessionLog(text);
  if (!parsed.ok) {
    return err({
      code: "MALFORMED_LINE",
      message: `line ${String(parsed.error.line)}: ${parsed.error.message}`,
    });
  }
  const replayed = replay(presets, parsed.value);
  if (!replayed.ok) {
    return err(replayDiagnostic(replayed.error));
  }
  return receiptOf(presets, parsed.value, replayed);
}

/** Reads and replays one frozen recording, preserving the file on any refusal. */
export function openLegacySessionFile(
  presets: Presets,
  path: string,
): Result<LegacySessionReceipt, LegacyDiagnostic> {
  const opened = openLegacySession(presets, readFileSync(path, "utf8"));
  return opened.ok ? opened : err({ ...opened.error, path });
}

const goldenHeaderSchema = z.strictObject({
  slice: z.int().min(0),
  kind: z.literal("header"),
  engineVersion: z.string().min(1),
  presetsVersion: z.string().min(1),
  worldHash: z.string().regex(/^[0-9a-f]{16}$/),
  hash: z.string().regex(/^[0-9a-f]{16}$/),
});

const goldenStepSchema = z.strictObject({
  slice: z.int().min(0),
  kind: z.literal("step"),
  step: z.int().min(1),
  input: z.unknown(),
  hash: z.string().regex(/^[0-9a-f]{16}$/),
});

const goldenOtherSchema = z.looseObject({
  slice: z.int().min(0),
  kind: z.enum(["draw", "event"]),
  step: z.int().min(0),
});

const goldenLineSchema = z.union([goldenHeaderSchema, goldenStepSchema, goldenOtherSchema]);
type GoldenLine = z.infer<typeof goldenLineSchema>;
type GoldenHeader = z.infer<typeof goldenHeaderSchema>;

interface GoldenBuild {
  readonly header: GoldenHeader;
  steps: number;
  finalHash: string;
}

function readGoldenLines(text: string): Result<GoldenLine[], LegacyDiagnostic> {
  if (!text.endsWith("\n")) {
    return err({ code: "MALFORMED_LINE", message: "the golden transcript lacks its line break" });
  }
  const lines = text.slice(0, -1).split("\n");
  const parsed: GoldenLine[] = [];
  for (const [index, line] of lines.entries()) {
    let raw: unknown;
    try {
      raw = JSON.parse(line);
    } catch {
      return err(malformed(index + 1, "not a JSON value"));
    }
    const result = goldenLineSchema.safeParse(raw);
    if (!result.success) {
      return err(malformed(index + 1, result.error.issues[0]?.message ?? "invalid"));
    }
    parsed.push(result.data);
  }
  return ok(parsed);
}

function applyGoldenLine(
  slices: Map<number, GoldenBuild>,
  line: GoldenLine,
): LegacyDiagnostic | undefined {
  if (line.kind === "header") {
    if (slices.has(line.slice) || line.slice !== slices.size) {
      return { code: "MALFORMED_LINE", message: `slice ${String(line.slice)} out of order` };
    }
    slices.set(line.slice, { header: line, steps: 0, finalHash: line.hash });
    return undefined;
  }
  const current = slices.get(line.slice);
  if (current === undefined) {
    return { code: "MALFORMED_LINE", message: `slice ${String(line.slice)} has no header` };
  }
  if (line.kind === "step") {
    if (line.step !== current.steps + 1) {
      return {
        code: "MALFORMED_LINE",
        message: `slice ${String(line.slice)} has out-of-order steps`,
      };
    }
    current.steps = line.step;
    current.finalHash = line.hash;
    return undefined;
  }
  return line.step === current.steps
    ? undefined
    : { code: "MALFORMED_LINE", message: `slice ${String(line.slice)} line ahead of its step` };
}

function finishGolden(
  slices: Map<number, GoldenBuild>,
): Result<LegacyGoldenReceipt, LegacyDiagnostic> {
  const receipts: LegacyGoldenReceipt["slices"] = [];
  for (let slice = 0; slice < slices.size; slice += 1) {
    const built = slices.get(slice);
    if (built === undefined) {
      return err({ code: "MALFORMED_LINE", message: `slice ${String(slice)} is missing` });
    }
    receipts.push({
      slice,
      engineVersion: built.header.engineVersion,
      presetsVersion: built.header.presetsVersion,
      worldHash: built.header.worldHash,
      hash: built.header.hash,
      steps: built.steps,
      finalHash: built.finalHash,
    });
  }
  return ok(legacyGoldenReceiptSchema.parse({ slices: receipts }));
}

/** Reads the symbolic golden transcript and returns the receipts it declares. */
export function readLegacyGolden(text: string): Result<LegacyGoldenReceipt, LegacyDiagnostic> {
  const lines = readGoldenLines(text);
  if (!lines.ok) {
    return lines;
  }
  const slices = new Map<number, GoldenBuild>();
  for (const line of lines.value) {
    const problem = applyGoldenLine(slices, line);
    if (problem !== undefined) {
      return err(problem);
    }
  }
  return finishGolden(slices);
}

/** The frozen versions required by the supported readers at BASE-02. */
export function supportedVersion(): {
  readonly engineVersion: string;
  readonly presetsVersion: string;
  readonly formatVersion: number;
} {
  return {
    engineVersion: ENGINE_VERSION,
    presetsVersion: PRESETS_VERSION,
    formatVersion: SESSION_FORMAT_VERSION,
  };
}
