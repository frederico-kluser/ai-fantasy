/** Presentation held outside the simulation and reconstructed from a saved log. */
import {
  castInputSchema,
  continuationSetupSchema,
  sceneSetupSchema,
  stepsOf,
  type SessionHeader,
  type SessionLog,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { blankRatings, type Evaluation } from "../evaluation/ratings.ts";
import { nameReader, presentEvent, type TranscriptEntry } from "../scene/transcript.ts";
import { spokenLinesThrough } from "./player-line-log.ts";
import { presentationEventSchema } from "./scene-protocol.ts";
import {
  scenePresentationSchema,
  type ScenePresentation,
  type SceneSetting,
} from "./session-protocol.ts";

/** The continuation setup held by a checked engine header, if present. */
export function continuingSetup(header: SessionHeader) {
  return header.setup["kind"] === "CONTINUATION"
    ? continuationSetupSchema.parse(header.setup)
    : null;
}

/** The settings shown when opening or replaying the log. */
export function settingOf(header: SessionHeader): SceneSetting {
  const continuing = continuingSetup(header);
  if (continuing !== null) {
    const { slice, sceneSeed, campaign } = continuing;
    const { place, grid, naturalTag, weather, startMinute, player } = slice;
    const seeds = { castSeed: campaign.castSeed, sceneSeed };
    return { seeds, place, grid: grid ?? place, naturalTag, weather, startMinute, player };
  }
  const { seeds, place, grid, naturalTag, weather, startMinute, player } = sceneSetupSchema.parse(
    header.setup,
  );
  return { seeds, place, grid: grid ?? place, naturalTag, weather, startMinute, player };
}

function namesFromHeader(header: SessionHeader): ScenePresentation["cast"] {
  const continuing = continuingSetup(header);
  if (continuing !== null) {
    return continuing.campaign.characters.map(({ id }) => ({ id, name: "" }));
  }
  const cast = castInputSchema.parse(header.setup["cast"]);
  return cast.characters.map(({ identity, archetype }, id) => ({ id, ...identity, archetype }));
}

const textRender = z.object({
  kind: z.literal("TEXT_RENDER"),
  fact: z.int().min(0),
  line: z.strictObject({ fala: z.string(), gesto: z.string() }),
});

function rendersThrough(log: SessionLog, step: number) {
  return new Map<number, z.infer<typeof textRender>["line"]>(
    log.entries.flatMap((entry) => {
      if (entry.kind !== "ai" || entry.role !== "textModel" || entry.step > step) {
        return [];
      }
      const render = textRender.safeParse(entry.call);
      return render.success ? [[render.data.fact, render.data.line] as const] : [];
    }),
  );
}

function linesThrough(
  log: SessionLog,
  step: number,
  cast: ScenePresentation["cast"],
): TranscriptEntry[] {
  const nameOf = nameReader(cast);
  const rendered = rendersThrough(log, step);
  const authored = spokenLinesThrough(log, step);
  return log.entries.flatMap((entry): TranscriptEntry[] => {
    if (entry.kind !== "event" || entry.step > step) {
      return [];
    }
    const checked = presentationEventSchema.safeParse(entry.event);
    if (!checked.success) {
      return [];
    }
    const event = checked.data;
    if (event.kind === "CharacterLeft") {
      return [presentEvent(event, nameOf, entry.step)];
    }
    return [
      presentEvent(event, nameOf, entry.step, rendered.get(event.fact), authored.get(event.fact)),
    ];
  });
}

function ratingsThrough(
  ratings: Evaluation | undefined,
  transcript: readonly TranscriptEntry[],
  complete: boolean,
): Evaluation | undefined {
  if (ratings === undefined) return undefined;
  const visible = new Set(transcript.map(({ id }) => id));
  return {
    ...ratings,
    lines: ratings.lines.filter(({ id }) => visible.has(id)),
    scene: complete ? ratings.scene : null,
  };
}

/** Names and the transcript visible at one recorded step. */
export function presentationAt(log: SessionLog, step: number): ScenePresentation {
  const stored = scenePresentationSchema.safeParse(log.header.presentation).data;
  const cast = stored?.cast ?? namesFromHeader(log.header);
  const saved = new Map(
    stored?.transcript.filter((line) => line.step <= step).map((line) => [line.id, line]),
  );
  const transcript = linesThrough(log, step, cast).map((line) => saved.get(line.id) ?? line);
  return {
    formatVersion: 1,
    cast,
    premise: stored?.premise,
    transcript,
    evaluation: ratingsThrough(stored?.evaluation, transcript, step === stepsOf(log)),
  };
}

/** Keeps the names and premise for the new slice, whose transcript starts empty. */
export function openingPresentation(display: ScenePresentation): ScenePresentation {
  const evaluation =
    display.evaluation?.blind === true ? { ...blankRatings(), blind: true } : undefined;
  return { ...display, transcript: [], evaluation };
}
