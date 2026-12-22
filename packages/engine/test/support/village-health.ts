/** Synthetic functional limits and appointments for VID-03. */
import { value } from "./village.ts";
import { START, needsState, through } from "./village-needs.ts";
import { meetingRequest, planMeetingOk, planStays, stayRequest } from "./village-visits.ts";
import { startVillageActivity, type VillageNeedsState } from "../../src/village/needs.ts";

export const INJURY = {
  fact: 60,
  resident: 0,
  cause: "INJURY",
  from: START,
  until: START + 14_400,
};

/** One accepted block of fifty minutes, both stays and its recorded attendance. */
export const CARE = {
  fact: 90,
  helperStay: 91,
  dependentStay: 92,
  helper: 1,
  dependent: 0,
  place: 0,
  bookedAt: START,
  accepted: true,
  from: START,
  until: START + 3000,
  received: { from: START, until: START + 3000 },
};

/** Submit untyped facts through the production schema. */
export function registry(episodes: readonly unknown[] = [], care: readonly unknown[] = []) {
  return { formatVersion: 1, episodes, care };
}

/** Idle time passes through the same exact counters used by a normal household. */
export function waitUntil(state: VillageNeedsState, seconds: number) {
  return through(
    value(startVillageActivity(state, { activity: "WAIT", until: START + seconds })),
    seconds,
  );
}

/** A third resident is present at the meeting without paying attention. */
export function observedState() {
  const state = needsState();
  const { foundation } = state;
  const span = [START, START + 1200] as const;
  const present = planStays(foundation, [
    stayRequest(70, 0, 0, "VISIT", span),
    stayRequest(71, 1, 0, "VISIT", span),
    stayRequest(72, 3, 0, "VISIT", span),
  ]);
  const visits = planMeetingOk(
    foundation,
    present,
    meetingRequest(73, 0, START, START + 1200, [0, 1]),
  );
  return { ...state, visits };
}
