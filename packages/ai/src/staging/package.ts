/** Builds a staged act from the engine's render event and presentation context (ai-integration §5.1). */
import {
  err,
  ok,
  type CharacterIdentity,
  type EngineEvent,
  type OutcomeBand,
  type RenderRequested,
  type Result,
  type SceneState,
  type Volume,
} from "@ai-fantasy/engine";

import { listenerInWords, peopleOf, speakerInWords } from "./characters.ts";
import { knownInWords, recentInWords, topicInWords, type EarlierLine } from "./facts.ts";
import type { StagingPackage, TextRenderRequest } from "./schema.ts";
import { nameOf, strength, timeInWords } from "./words.ts";

/** The author at the decision point and presentation details outside the engine state. */
export interface StagingInput {
  readonly state: SceneState;
  readonly event: RenderRequested;
  readonly identities: readonly CharacterIdentity[];
  readonly place: string;
  readonly premise: string;
  readonly recentLines: readonly EarlierLine[];
  readonly events: readonly EngineEvent[];
}

/** The presentation made ready for the browser to request rendering. */
export type StagingContext = Pick<
  TextRenderRequest,
  "fact" | "package" | "knownNames" | "fallback"
>;

const VOLUMES: Readonly<Record<Volume, string>> = {
  WHISPER: "voz baixa",
  NORMAL: "voz habitual",
  SHOUT: "voz alta",
};
const OUTCOMES: Readonly<Record<OutcomeBand, string>> = {
  ENTHUSIASTIC: "aceita com entusiasmo",
  ACCEPT: "aceita",
  PARTIAL: "aceita em parte",
  REFUSE: "recusa",
  HARD_REFUSE: "recusa firmemente",
};
const RULES = [
  "Use português do Brasil no registro indicado.",
  "Encene o ato sem inventar fatos ou pensamentos de outras pessoas.",
  "Escreva por extenso e use apenas os fatos que o personagem conhece.",
];

function actorSignals(input: StagingInput): string[] {
  const { signals } = input.state.world.presets;
  const visible = input.events.flatMap((event) =>
    event.kind === "SignalPerceived" &&
    event.channel === "VISUAL" &&
    event.emitter === input.event.speaker
      ? [nameOf(signals, event.signal, "sinal visível")]
      : [],
  );
  return [...new Set(visible)];
}

function allowedNames(input: StagingInput, staging: StagingPackage): string[] {
  const name = peopleOf(input.identities);
  const present = input.state.characters.map(({ id }) => name(id));
  const known = staging.knownFacts.flatMap(({ people }) => people);
  const setting = [staging.premise, staging.scene.place, staging.scene.weather].join(" ");
  const written = [...setting.matchAll(/(?:^|[^\p{L}\p{M}])(\p{Lu}[\p{L}\p{M}'’-]*)/gu)].flatMap(
    (match) => match[1] ?? [],
  );
  return [...new Set([...present, ...known, ...written])];
}

function actInWords(
  event: RenderRequested,
  topic: string,
  presets: SceneState["world"]["presets"],
): StagingPackage["act"] {
  const { label } = event;
  const object = nameOf(presets.requestObjects, label.object ?? "", "");
  return {
    act: nameOf(presets.acts, label.act, "ato"),
    tone: nameOf(presets.tones, label.tone, "tom neutro"),
    intensity: strength(label.intensity),
    topic: object === "" ? topic : `${topic}, sobre ${object}`,
    volume: VOLUMES[label.volume],
    outcome: event.band === null ? null : OUTCOMES[event.band],
    lie: label.isFalse,
  };
}

function stagePackage(
  input: StagingInput,
  speaker: SceneState["characters"][number],
): StagingPackage {
  const { event, state, identities } = input;
  const { presets, scene } = state.world;
  const name = peopleOf(identities);
  const place = nameOf(presets.places, input.place, "local da cena");
  const identity = identities.find(({ id }) => id === speaker.id);
  const known = knownInWords({
    speaker,
    facts: state.facts,
    known: event.knownFacts,
    presets,
    name,
  });
  const topic = topicInWords(event.label.topic, { place, known, presets, name });
  return {
    premise: input.premise,
    scene: {
      place,
      time: timeInWords(scene.startMinute, event.tick),
      weather: nameOf(presets.weathers, scene.weather.id, "tempo do lugar"),
    },
    speaker: speakerInWords(speaker, identity, presets, actorSignals(input)),
    listeners: event.listeners.map(({ id }) => listenerInWords(speaker, id, name(id), presets)),
    act: actInWords(event, topic, presets),
    knownFacts: known.map(({ words }) => words),
    recentLines: recentInWords(speaker, input.recentLines),
    rules: RULES,
  };
}

/** Prepares the spoken act without sending state values or unseen events to the model. */
export function buildStagingPackage(
  input: StagingInput,
): Result<StagingContext, "SPEAKER_MISSING"> {
  const { event, state } = input;
  const speaker = state.characters.find(({ id }) => id === event.speaker);
  if (speaker === undefined) {
    return err("SPEAKER_MISSING");
  }
  const { act, tone, targets } = event.label;
  const target = targets !== "GROUP" && targets.length === 1 ? targets[0] : undefined;
  const staging = stagePackage(input, speaker);
  return ok({
    fact: event.fact,
    package: staging,
    knownNames: allowedNames(input, staging),
    fallback: {
      act,
      tone,
      target: target === undefined ? null : peopleOf(input.identities)(target),
    },
  });
}
