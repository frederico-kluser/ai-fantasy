import { MAX_CHOICE_OPTIONS, type PlayerLineInput } from "@ai-fantasy/ai";
import { z } from "zod";

import { PRESETS } from "../../engine/presets.ts";
import {
  playerLineResponseSchema,
  type PlayerInputContext,
  type PlayerLineResponse,
} from "../../engine/player-line-protocol.ts";
import type { PlayerMenu, SceneView } from "../../engine/scene-protocol.ts";
import type { ScenePresentation, SceneSetting } from "../../engine/session-protocol.ts";
import { DAY_PHASE_NAMES, nameIn } from "../../playground/labels.ts";
import { availableTopics } from "../act-options.ts";
import { nameReader, type NameOf } from "../transcript.ts";

const errorResponse = z.object({ error: z.object({ code: z.string(), message: z.string() }) });
const MANUAL = "Escolha o ato no menu.";

function memoryText(fact: PlayerInputContext["facts"][number], nameOf: NameOf): string {
  const participants = fact.people.map(nameOf).join(", ");
  const offenders = fact.offenders.map(nameOf).join(", ");
  const roles = participants === "" ? "" : ` · ${participants}`;
  const blame = offenders === "" ? "ninguém" : offenders;
  return `${fact.description}${roles} · ${fact.perspective} · culpado na sua lembrança: ${blame}`;
}

interface PlayerLineScene {
  readonly setup: Pick<SceneSetting, "place" | "naturalTag" | "weather">;
  readonly cast: ScenePresentation["cast"];
  readonly view: SceneView;
}

/** Builds the route input from the player's view and the scene's presentation names. */
export function playerLineRequest(
  line: string,
  scene: PlayerLineScene,
  menu: PlayerMenu,
  context: PlayerInputContext,
): PlayerLineInput {
  const nameOf = nameReader(scene.cast);
  const facts = context.facts.map((fact) => ({ ...fact, description: memoryText(fact, nameOf) }));
  const topicMenu = { ...menu, facts };
  const people = context.people.map((id) => ({ id, name: nameOf(id) }));
  const { place, naturalTag, weather } = scene.setup;
  const surroundings =
    naturalTag === null ? [] : [`ambiente natural: ${nameIn(PRESETS.associationTags, naturalTag)}`];
  const description = [
    nameIn(PRESETS.places, place),
    ...surroundings,
    nameIn(PRESETS.weathers, weather),
    DAY_PHASE_NAMES[context.phase],
  ].join(" · ");
  const entities = availableTopics({ view: scene.view, menu: topicMenu, nameOf })
    .slice(0, MAX_CHOICE_OPTIONS - 2)
    .map(({ label, topic }) => ({ description: label, topic }));
  return {
    line,
    speaker: nameOf(context.point.player),
    people,
    listeners: context.listeners.map((id) => ({ id, name: nameOf(id) })),
    scene: description,
    knownFacts: facts.map(({ description }) => description),
    entities,
  };
}

function manual(kind: string, message: string): PlayerLineResponse {
  return { outcome: "MENU", failure: { kind }, message, record: null };
}

/** Sends one line to the local server and turns any invalid response into menu mode. */
export async function readPlayerLineInBrowser(
  input: PlayerLineInput,
  signal: AbortSignal,
): Promise<PlayerLineResponse> {
  try {
    const response = await fetch("/api/som/player-line", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
      signal,
    });
    const body: unknown = await response.json().catch(() => undefined);
    if (!response.ok) {
      const decoded = errorResponse.safeParse(body);
      return decoded.success
        ? manual(decoded.data.error.code, decoded.data.error.message)
        : manual("HTTP_ERROR", `O servidor recusou a fala. ${MANUAL}`);
    }
    const decoded = playerLineResponseSchema.safeParse(body);
    return decoded.success
      ? decoded.data
      : manual("INVALID_RESPONSE", `A leitura veio fora do formato esperado. ${MANUAL}`);
  } catch {
    return manual("NETWORK", `Falha na conexão com o servidor local. ${MANUAL}`);
  }
}
