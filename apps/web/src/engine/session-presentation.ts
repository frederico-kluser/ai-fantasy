/** Presentation held outside the simulation and reconstructed from a saved log. */
import {
  CAST_MAX,
  continuationSetupSchema,
  sceneSetupSchema,
  type SessionHeader,
  type SessionLog,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { nameReader, presentEvent, type TranscriptEntry } from "../scene/transcript.ts";
import { presentationEventSchema } from "./scene-protocol.ts";
import {
  scenePresentationSchema,
  type ScenePresentation,
  type SceneSetting,
} from "./session-protocol.ts";

const legacyCast = z.object({
  characters: z.array(z.object({ identity: z.object({ name: z.string() }) })).max(CAST_MAX),
});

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
  const cast = legacyCast.parse(header.setup["cast"]);
  return cast.characters.map(({ identity }, id) => ({ id, name: identity.name }));
}

const textRender = z.object({
  kind: z.literal("TEXT_RENDER"),
  fact: z.int().min(0),
  line: z.strictObject({ fala: z.string(), gesto: z.string() }),
});

function rendersThrough(log: SessionLog, step: number) {
  return new Map<string, z.infer<typeof textRender>["line"]>(
    log.entries.flatMap((entry) => {
      if (entry.kind !== "ai" || entry.role !== "textModel" || entry.step > step) {
        return [];
      }
      const render = textRender.safeParse(entry.call);
      return render.success ? [[`act-${String(render.data.fact)}`, render.data.line] as const] : [];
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
  return log.entries.flatMap((entry): TranscriptEntry[] => {
    if (entry.kind !== "event" || entry.step > step) {
      return [];
    }
    const checked = presentationEventSchema.safeParse(entry.event);
    if (!checked.success) {
      return [];
    }
    const line = presentEvent(checked.data, nameOf, entry.step);
    return [{ ...line, ...rendered.get(line.id) }];
  });
}

/** Names and the transcript visible at one recorded step. */
export function presentationAt(log: SessionLog, step: number): ScenePresentation {
  const stored = scenePresentationSchema.safeParse(log.header.presentation).data;
  const cast = stored?.cast ?? namesFromHeader(log.header);
  const saved = new Map(
    stored?.transcript.filter((line) => line.step <= step).map((line) => [line.id, line]),
  );
  const transcript = linesThrough(log, step, cast).map((line) => saved.get(line.id) ?? line);
  return { formatVersion: 1, cast, premise: stored?.premise, transcript };
}

/** Keeps the names and premise for the new slice, whose transcript starts empty. */
export function openingPresentation(display: ScenePresentation): ScenePresentation {
  return { ...display, transcript: [] };
}
