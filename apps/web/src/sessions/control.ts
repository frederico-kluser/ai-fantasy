/** App-level session operations. Every state change passes through the worker. */
import { ok } from "@ai-fantasy/engine";

import type { EngineAnswer, EngineClient } from "../engine/client.ts";
import type {
  ManagedScene,
  SceneCommand,
  ScenePresentation,
  SceneResult,
} from "../engine/session-protocol.ts";
import type { SceneData } from "../scene/useSceneRun.ts";
import {
  branchLocation,
  listCampaigns,
  newLocation,
  nextLocation,
  readSlice,
  sessionProblem,
  writeSlice,
  type SceneArchive,
  type SceneLocation,
} from "./api.ts";

type Outcome<Kind extends SceneResult["kind"]> = Extract<SceneResult, { kind: Kind }>;

function matches<Kind extends SceneResult["kind"]>(
  value: SceneResult,
  kind: Kind,
): value is Outcome<Kind> {
  return value.kind === kind;
}

/** A worker command whose result is checked for the expected action. */
export async function commandResult<Kind extends SceneResult["kind"]>(
  engine: EngineClient,
  command: SceneCommand,
  kind: Kind,
): Promise<EngineAnswer<Outcome<Kind>>> {
  const result = await engine.manageScene(command);
  if (!result.ok) {
    return result;
  }
  return matches(result.value, kind)
    ? ok(result.value)
    : sessionProblem("O worker respondeu com outro tipo de sessão.");
}

/** A copy of the current presentation for the archive header. */
function displayOf(scene: SceneData): ScenePresentation {
  const { cast, premise, transcript, evaluation } = scene;
  return { formatVersion: 1, cast: [...cast], premise, transcript: [...transcript], evaluation };
}

/** Reads the same checked log the site sends to the session routes. */
export function readArchive(
  engine: EngineClient,
  scene: SceneData,
): Promise<EngineAnswer<SceneArchive>> {
  return commandResult(engine, { kind: "archive", display: displayOf(scene) }, "archived");
}

function sceneOf(opened: ManagedScene, location: SceneLocation): SceneData {
  const { display, ...frame } = opened;
  return {
    ...frame,
    location,
    cast: display.cast,
    premise: display.premise,
    transcript: display.transcript,
    evaluation: display.evaluation,
  };
}

function sceneAnswer(
  result: EngineAnswer<Outcome<"opened">>,
  location: SceneLocation,
): EngineAnswer<SceneData> {
  return result.ok ? ok(sceneOf(result.value.scene, location)) : result;
}

/** Writes the current archive at the current campaign address. */
export async function saveScene(
  engine: EngineClient,
  scene: SceneData,
  title: string,
): Promise<EngineAnswer<SceneData>> {
  const archive = await readArchive(engine, scene);
  if (!archive.ok) {
    return archive;
  }
  const stored = await writeSlice({ ...scene.location, title }, archive.value);
  return stored.ok ? ok({ ...scene, location: stored.value }) : stored;
}

type Load = Extract<SceneCommand, { kind: "load" }>;

/** Loads a saved file in read-only replay or ready to continue playing. */
export async function loadScene(
  engine: EngineClient,
  location: SceneLocation,
  mode: Load["mode"],
): Promise<EngineAnswer<SceneData>> {
  const text = await readSlice(location);
  if (!text.ok) {
    return text;
  }
  return sceneAnswer(
    await commandResult(engine, { kind: "load", text: text.value, mode }, "opened"),
    location,
  );
}

type ReplayMove = Extract<SceneCommand, { kind: "next" | "seek" }>;

/** Advances or seeks the replay without writing to the saved slice. */
export async function moveReplay(
  engine: EngineClient,
  location: SceneLocation,
  command: ReplayMove,
): Promise<EngineAnswer<SceneData>> {
  return sceneAnswer(await commandResult(engine, command, "opened"), location);
}

/** Saves a distinct branch, then opens it for live play after the save succeeds. */
export async function forkScene(
  engine: EngineClient,
  scene: SceneData,
): Promise<EngineAnswer<SceneData>> {
  if (scene.lastStep === null) {
    const original = await saveScene(engine, scene, scene.location.title);
    if (!original.ok) {
      return original;
    }
  }
  const forked = await commandResult(
    engine,
    {
      kind: "fork",
      step: scene.view.steps,
      display: displayOf(scene),
    },
    "archived",
  );
  if (!forked.ok) {
    return forked;
  }
  const stored = await writeSlice(branchLocation(scene.location), forked.value);
  if (!stored.ok) {
    return stored;
  }
  const loaded = await commandResult(
    engine,
    { kind: "load", mode: "RESUME", text: forked.value.text },
    "opened",
  );
  return sceneAnswer(loaded, stored.value);
}

/** The gap and new setting chosen by the player. */
export type NextSlice = Omit<Extract<SceneCommand, { kind: "continue" }>, "kind" | "display">;

/** Saves the finished slice before replacing it with the next one. */
export async function continueScene(
  engine: EngineClient,
  scene: SceneData,
  draft: NextSlice,
): Promise<EngineAnswer<SceneData>> {
  const saved = await saveScene(engine, scene, scene.location.title);
  if (!saved.ok) {
    return saved;
  }
  const campaigns = await listCampaigns();
  if (!campaigns.ok) {
    return campaigns;
  }
  const parent = campaigns.value.find(({ id }) => id === saved.value.location.campaign);
  const opened = await commandResult(
    engine,
    { ...draft, kind: "continue", display: displayOf(scene) },
    "opened",
  );
  if (!opened.ok) {
    return opened;
  }
  const location = nextLocation(
    saved.value.location,
    opened.value.scene.slice,
    parent?.sliceIds ?? [],
  );
  return ok(sceneOf(opened.value.scene, location));
}

type Seeds = Extract<SceneCommand, { kind: "restart" }>["seeds"];

/** Saves the current slice and opens a fresh variation with the selected seeds. */
export async function restartScene(
  engine: EngineClient,
  scene: SceneData,
  seeds: Seeds,
): Promise<EngineAnswer<SceneData>> {
  const saved = await saveScene(engine, scene, scene.location.title);
  if (!saved.ok) {
    return saved;
  }
  const opened = await commandResult(
    engine,
    { kind: "restart", seeds, display: displayOf(scene) },
    "opened",
  );
  const location = scene.continuation ? branchLocation(saved.value.location) : newLocation();
  return sceneAnswer(opened, location);
}
