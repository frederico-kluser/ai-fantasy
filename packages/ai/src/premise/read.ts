import {
  AGE_BANDS,
  ASSOCIATION_TAG_IDS,
  BOND_ARCHETYPE_IDS,
  BP_MAX,
  CHARACTER_ARCHETYPE_IDS,
  DAY_PHASES,
  DAY_STATE_IDS,
  DRIVE_IDS,
  HISTORY_EVENT_IDS,
  PLACE_IDS,
  SPEECH_REGISTERS,
  WEATHER_IDS,
  err,
  ok,
  type CastInputData,
  type DayPhase,
  type PlaceId,
  type Presets,
  type Result,
} from "@ai-fantasy/engine";

import type { ReadAnswer, ReadAnswers } from "../answers.ts";
import type { SystemOnePort } from "../ports.ts";
import { buildBondCalls, buildCharacterCalls, buildSceneCall } from "../prompts/premise.ts";
import { CONFIRMATION_THRESHOLD_BP } from "../reading.ts";
import { type DecisionReadingFailure, readDecision } from "../system-one.ts";
import {
  type PremiseDraft,
  type PremiseFlag,
  type PremiseRequest,
  premiseDraftSchema,
} from "./model.ts";

type CharacterDraftInput = CastInputData["characters"][number];
type BondDraftInput = NonNullable<CastInputData["bonds"]>[number];
type EventDraftInput = NonNullable<BondDraftInput["events"]>[number];

const START_MINUTE: Readonly<Record<DayPhase, number>> = {
  DAWN: 180,
  MORNING: 540,
  AFTERNOON: 900,
  EVENING: 1200,
  LATE_NIGHT: 1350,
};

const SEEDED_NAMES = [
  "Lia",
  "Bento",
  "Mara",
  "Otávio",
  "Cora",
  "Caio",
  "Tereza",
  "Rui",
  "Nara",
  "Davi",
  "Luz",
  "Ivo",
] as const;
const PLAYER_MARK = /^eu sou\s+/iu;
const COUNT_OPTIONS = ["2", "3", "4", "5", "6", "7", "8"] as const;
const DRIVE_OPTIONS = [...DRIVE_IDS, "NONE"] as const;

function option(answers: ReadAnswers, id: string): string {
  const answer = answers[id];
  if (answer?.type !== "choice") {
    throw new Error(`missing validated choice: ${id}`);
  }
  return answer.choice;
}

function pick<T extends string>(answers: ReadAnswers, id: string, options: readonly T[]): T {
  const selected = option(answers, id);
  const found = options.find((entry) => entry === selected);
  if (found === undefined) {
    throw new Error(`no preset for validated choice: ${id}`);
  }
  return found;
}

function playerOf(answers: ReadAnswers, lines: readonly string[]): number | null {
  const marked = lines.findIndex((line) => PLAYER_MARK.test(line.trimStart()));
  if (marked >= 0) {
    return marked;
  }
  const reading = answers["playerPresent"];
  if (reading?.type !== "noul") {
    throw new Error("missing validated player presence");
  }
  return reading.yes ? 0 : null;
}

function sceneOf(answers: ReadAnswers, lines: readonly string[]) {
  const place = pick(answers, "place", [...PLACE_IDS, "OTHER"]);
  const tag = pick(answers, "naturalTag", [...ASSOCIATION_TAG_IDS, "NONE"]);
  return {
    place: place === "OTHER" ? ("social_interior" as const) : place,
    naturalTag: tag === "NONE" ? null : tag,
    weather: pick(answers, "weather", WEATHER_IDS),
    startMinute: START_MINUTE[pick(answers, "dayPhase", DAY_PHASES)],
    player: playerOf(answers, lines),
  };
}

function identityOf(line: string, fallback: string) {
  const text = line.trim().replace(PLAYER_MARK, "");
  const pivot = text.indexOf(":");
  if (pivot <= 0) {
    return { name: fallback, description: text };
  }
  return { name: text.slice(0, pivot).trim(), description: text.slice(pivot + 1).trim() };
}

function associationOf(choice: string): CharacterDraftInput["association"] {
  const tag = ASSOCIATION_TAG_IDS.find(
    (id) => choice === `fear_${id}` || choice === `attachment_${id}`,
  );
  return tag === undefined
    ? null
    : { kind: choice.startsWith("fear_") ? "FEAR" : "ATTACHMENT", tag };
}

function readCharacter(
  answers: ReadAnswers,
  index: number,
  line: string,
  fallback: string,
): CharacterDraftInput {
  const key = `c${String(index)}`;
  const drives = [`${key}.drive1`, `${key}.drive2`].map((id) => pick(answers, id, DRIVE_OPTIONS));
  return {
    archetype: pick(answers, `${key}.archetype`, CHARACTER_ARCHETYPE_IDS),
    identity: {
      ...identityOf(line, fallback),
      ageBand: pick(answers, `${key}.ageBand`, AGE_BANDS),
      speechRegister: pick(answers, `${key}.register`, SPEECH_REGISTERS),
    },
    dayState: pick(answers, `${key}.dayState`, DAY_STATE_IDS),
    dominantDrives: [...new Set(drives.filter((drive) => drive !== "NONE"))],
    association: associationOf(option(answers, `${key}.association`)),
  };
}

function nameOf(seed: number, index: number, place: PlaceId): string {
  const entry = (seed + index + PLACE_IDS.indexOf(place)) % SEEDED_NAMES.length;
  return SEEDED_NAMES[entry] ?? "Lia";
}

function castCharacters(
  answers: ReadAnswers,
  request: PremiseRequest,
  place: PlaceId,
): CharacterDraftInput[] {
  const { castSeed, characterLines } = request;
  if (characterLines.length > 0) {
    return characterLines.map((line, index) =>
      readCharacter(answers, index, line, nameOf(castSeed, index, place)),
    );
  }
  const count = Number(pick(answers, "characterCount", COUNT_OPTIONS));
  return Array.from({ length: count }, (_, index) => ({
    archetype:
      CHARACTER_ARCHETYPE_IDS[(castSeed + index) % CHARACTER_ARCHETYPE_IDS.length] ?? "caretaker",
    identity: { name: nameOf(castSeed, index, place) },
  }));
}

function pastEvent(
  answers: ReadAnswers,
  field: string,
  pair: readonly [number, number],
): EventDraftInput | null {
  const event = pick(answers, field, [...HISTORY_EVENT_IDS, "NONE"]);
  if (event === "NONE") {
    return null;
  }
  const by = pick(answers, `${field}By`, ["FIRST", "SECOND"]);
  return { event, author: by === "FIRST" ? pair[0] : pair[1] };
}

function bondOf(answers: ReadAnswers, first: number, second: number): BondDraftInput {
  const key = `p${String(first)}_${String(second)}`;
  const choice = option(answers, `${key}.bond`);
  const archetype = BOND_ARCHETYPE_IDS.find((id) => [id, `${id}.ab`, `${id}.ba`].includes(choice));
  if (archetype === undefined) {
    throw new Error(`no bond preset for validated choice: ${choice}`);
  }
  const pair = [first, second] as const;
  const [a, b] = choice.endsWith(".ba") ? [second, first] : pair;
  const events =
    archetype === "strangers"
      ? []
      : [
          pastEvent(answers, `${key}.event1`, pair),
          pastEvent(answers, `${key}.event2`, pair),
        ].filter((event) => event !== null);
  return { a, b, archetype, events };
}

function bondsOf(answers: ReadAnswers, lines: readonly string[]): BondDraftInput[] {
  return lines.flatMap((_, first) =>
    lines.slice(first + 1).map((_, offset) => bondOf(answers, first, first + 1 + offset)),
  );
}

function flagsOf(answers: ReadAnswers): PremiseFlag[] {
  return Object.entries(answers).flatMap(([id, answer]) => {
    const confidence =
      answer.type === "noul"
        ? Math.max(answer.probability, BP_MAX - answer.probability)
        : answer.top;
    const unmappedPlace = id === "place" && answer.type === "choice" && answer.choice === "OTHER";
    return confidence < CONFIRMATION_THRESHOLD_BP || unmappedPlace ? [{ id, confidence }] : [];
  });
}

function draftOf(answers: ReadAnswers, request: PremiseRequest): PremiseDraft {
  const scene = sceneOf(answers, request.characterLines);
  return premiseDraftSchema.parse({
    ...scene,
    cast: {
      characters: castCharacters(answers, request, scene.place),
      bonds: bondsOf(answers, request.characterLines),
    },
    lowConfidence: flagsOf(answers),
  });
}

/** Reads a premise in bounded batches and maps the accepted answers to an editable draft. */
export async function readPremise(
  port: SystemOnePort,
  request: PremiseRequest,
  presets: Presets,
): Promise<Result<PremiseDraft, DecisionReadingFailure>> {
  const calls = [
    buildSceneCall(request, presets),
    ...buildCharacterCalls(request, presets),
    ...buildBondCalls(request, presets),
  ];
  const answers: Record<string, ReadAnswer> = {};
  for (const call of calls) {
    const reading = await readDecision(port, call);
    if (!reading.ok) {
      return err(reading.error);
    }
    Object.assign(answers, reading.value.answers);
  }
  return ok(draftOf(answers, request));
}
