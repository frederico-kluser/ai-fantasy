/** Three residents in one real encounter with a reproducible perception draw. */
import type { ActLabel } from "../../src/acts/label.ts";
import { decideEncounter, openEncounter } from "../../src/village/encounter.ts";
import type { EncounterState } from "../../src/village/encounter-types.ts";
import { forcing } from "./acts.ts";
import { aSceneState, idOf } from "./scene.ts";
import { instant, value } from "./village.ts";
import { SQUARE, TAKE_TURN, WHISPER } from "./village-encounter.ts";
import { baseFoundation, factId } from "./village-foundation.ts";
import { meetingRequest, planMeetingOk, planStays, stayRequest } from "./village-visits.ts";

export const AT = 86400;
export const REQUEST: ActLabel = {
  ...WHISPER,
  act: "REQUEST",
  object: "MONEY",
  topic: { type: "PERSON", person: idOf(1) },
};

export function opening(fragment = true, start = AT, meeting = 19) {
  const foundation = baseFoundation();
  const until = start + 3600;
  const attention = [0, 4, 5];
  const stays = planStays(
    foundation,
    attention.map((resident) =>
      stayRequest(10 + resident, resident, SQUARE, "LEISURE", [start, until]),
    ),
  );
  const visits = planMeetingOk(
    foundation,
    stays,
    meetingRequest(meeting, SQUARE, start, until, attention),
  );
  const scene = aSceneState({
    positions: [3, 4, 5].map((x) => ({ x, y: 1 })),
    player: 0,
    control: "MANUAL",
  });
  const forced = [forcing("HEAR_FRAGMENT", Number(fragment), 2)];
  return value(
    openEncounter({
      foundation,
      visits,
      meetingId: factId(meeting),
      at: instant(start),
      scene: { ...scene, forced },
    }),
  );
}

export function issue(state: EncounterState, act: ActLabel) {
  const waiting = value(decideEncounter(state, TAKE_TURN));
  return value(decideEncounter(waiting.encounter, { kind: "PLAYER_ACT", act }));
}

export function exchangeDecision(fragment = true, act = REQUEST) {
  return issue(opening(fragment), act);
}

export function forgedHearing() {
  const decision = exchangeDecision();
  const events = decision.events.map((row) =>
    row.kind === "ActResolved"
      ? {
          ...row,
          listeners: row.listeners.map((listener) => ({
            ...listener,
            perspective: "DIRECT" as const,
            tone: "NEUTRAL" as const,
          })),
        }
      : row,
  );
  return { ...decision, events };
}
