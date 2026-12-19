/**
 * Reproducible encounter case for LAR-03. It observes the prompt cases on the
 * checked-in two-family foundation and the default local scene: the third
 * resident entering after a whisper, an urgency interrupting a fifteen-second
 * speech, nine residents at the square, an entry at second six with an urgency
 * and a charge at seven, the legacy step parity and the village deadline
 * outside the local scene. No clock, randomness, network or model is used.
 */
import {
  advanceEncounter,
  advanceVillage,
  createTransactionState,
  createVillageAdvanceState,
  decideEncounter,
  emptyAgenda,
  emptyVillageVisits,
  openEncounter,
  projectEncounterParticipants,
  projectVillageArchive,
  scheduleEvent,
  step,
  type EncounterState,
  type Presets,
  type VillageArchive,
  type VillageFoundation,
  type VillageRule,
} from "@ai-fantasy/engine";

import {
  accountOf,
  advanceRaw,
  BASE,
  CHAT,
  decideWith,
  factOf,
  instantOf,
  loadFoundation,
  meeting,
  must,
  nineResidentFoundation,
  nineVisits,
  operationOf,
  presets,
  residentOf,
  STAY_END,
  stay,
  threeCharacterScene,
  twoCharacterScene,
  twoResidentVisits,
  WHISPER,
} from "./village-encounter-fixtures.ts";

function seesFact(
  archive: VillageArchive,
  resident: number,
  at: number,
  occurredAt: number,
): boolean {
  const projection = must(
    projectVillageArchive(archive, {
      observer: { kind: "RESIDENT", resident: residentOf(resident) },
      at: instantOf(at),
    }),
  );
  return projection.facts.some((fact) => fact.occurredAt === occurredAt);
}

function thirdEntersAfterWhisper(loaded: Presets, foundation: VillageFoundation) {
  const setup = twoResidentVisits(foundation);
  const opened = must(
    openEncounter({
      foundation,
      visits: setup.visits,
      meetingId: setup.meetingId,
      at: instantOf(BASE),
      scene: twoCharacterScene(loaded),
    }),
  );
  const decided = decideWith(opened, WHISPER);
  const act = decided.encounter.decided;
  if (act === null) throw new Error("the whisper should be decided");
  const advanced = advanceRaw(decided.encounter, [
    { kind: "ARRIVAL", eventId: 20, instant: BASE + 6, resident: 2 },
  ]);
  const atSix = must(
    projectEncounterParticipants(foundation, setup.visits, {
      meetingId: setup.meetingId,
      at: instantOf(BASE + 6),
    }),
  );
  return {
    listeners: act.listeners.map((listener) => listener.resident),
    pendingTicks: decided.encounter.pending.ticks,
    nextInstant: decided.encounter.nextInstant,
    arrivalAt: advanced.encounter.facts.find((fact) => fact.kind === "EXTERNAL")?.at ?? null,
    entrantSeesWhisper: seesFact(advanced.encounter.archive, 2, BASE + 20, BASE),
    hearerSeesWhisper: seesFact(advanced.encounter.archive, 1, BASE + 20, BASE),
    observersAtSix: atSix.groups.observers,
  };
}

function interruptByUrgency(loaded: Presets, foundation: VillageFoundation) {
  const setup = twoResidentVisits(foundation);
  const opened = must(
    openEncounter({
      foundation,
      visits: setup.visits,
      meetingId: setup.meetingId,
      at: instantOf(BASE),
      scene: twoCharacterScene(loaded),
    }),
  );
  const decided = decideWith(opened, CHAT);
  const advanced = advanceRaw(decided.encounter, [
    { kind: "URGENCY", eventId: 30, instant: BASE + 7 },
  ]);
  const outcome = advanced.outcome;
  return {
    kind: outcome.kind,
    eventId: outcome.kind === "INTERRUPTED" ? outcome.eventId : null,
    executedTicks: outcome.kind === "INTERRUPTED" ? outcome.executedTicks : null,
    cancelledTicks: outcome.kind === "INTERRUPTED" ? outcome.cancelledTicks : null,
    bodySeconds: outcome.kind === "INTERRUPTED" ? outcome.bodySeconds : null,
    nextInstant: advanced.encounter.nextInstant,
    stateTick: advanced.encounter.scene.tick,
    pending: advanced.encounter.pending,
    actFactAt: advanced.encounter.facts.find((fact) => fact.kind === "ACT")?.at ?? null,
  };
}

function enterAtSixUrgencyAtSeven(loaded: Presets, foundation: VillageFoundation) {
  const setup = twoResidentVisits(foundation);
  const opened = must(
    openEncounter({
      foundation,
      visits: setup.visits,
      meetingId: setup.meetingId,
      at: instantOf(BASE),
      scene: twoCharacterScene(loaded),
    }),
  );
  const decided = decideWith(opened, CHAT);
  const raw = [
    { kind: "CHARGE", eventId: 41, instant: BASE + 7, resident: 0, amount: 7 },
    { kind: "URGENCY", eventId: 40, instant: BASE + 7 },
    { kind: "ARRIVAL", eventId: 39, instant: BASE + 6, resident: 2 },
  ];
  const advanced = advanceRaw(decided.encounter, raw);
  const repeated = advanceRaw(advanced.encounter, raw);
  const external = advanced.encounter.facts.filter((fact) => fact.kind === "EXTERNAL");
  return {
    external: external.map((fact) => ({ at: fact.at, kind: fact.event.kind })),
    charges: advanced.encounter.archive.facts.filter((fact) => fact.kind === "PAYMENT").length,
    applied: advanced.encounter.applied.length,
    repeatedOutcome: repeated.outcome.kind,
    repeatedFacts: repeated.encounter.facts.length,
    firstFacts: advanced.encounter.facts.length,
  };
}

function ninePeople(foundation: VillageFoundation) {
  const nine = nineResidentFoundation(foundation);
  const stays = nineVisits(nine);
  const observerVisits = meeting(nine, stays, 300, [0, 1, 2, 3, 4, 5, 6, 7], [BASE, STAY_END]);
  const overflowVisits = meeting(nine, stays, 301, [0, 1, 2, 3, 4, 5, 6, 7, 8], [BASE, STAY_END]);
  const observer = must(
    projectEncounterParticipants(nine, observerVisits, {
      meetingId: factOf(300),
      at: instantOf(BASE + 10),
    }),
  );
  const overflow = must(
    projectEncounterParticipants(nine, overflowVisits, {
      meetingId: factOf(301),
      at: instantOf(BASE + 10),
    }),
  );
  const secondVisits = meeting(nine, observerVisits, 302, [8], [BASE + 50, BASE + 60]);
  const second = must(
    projectEncounterParticipants(nine, secondVisits, {
      meetingId: factOf(302),
      at: instantOf(BASE + 55),
    }),
  );
  return {
    observer: {
      cast: observer.groups.cast,
      observers: observer.groups.observers,
      present: observer.groups.present.length,
    },
    overflow: {
      cast: overflow.groups.cast,
      castOverflow: overflow.groups.castOverflow,
      attention: overflow.groups.attention.length,
    },
    secondMeetingCast: second.groups.cast,
  };
}

function legacyParity(loaded: Presets, foundation: VillageFoundation) {
  let visits = emptyVillageVisits();
  for (let resident = 0; resident < 3; resident += 1) {
    visits = stay(foundation, visits, 40 + resident, resident, [BASE, BASE + 10_000]);
  }
  visits = meeting(foundation, visits, 50, [0, 1, 2], [BASE, BASE + 10_000]);
  let encounter: EncounterState = must(
    openEncounter({
      foundation,
      visits,
      meetingId: factOf(50),
      at: instantOf(BASE),
      scene: threeCharacterScene(loaded),
    }),
  );
  let legacyState = threeCharacterScene(loaded);
  let steps = 0;
  let sameEvents = true;
  let sameDraws = true;
  let sameState = true;
  for (let index = 0; index < 3; index += 1) {
    if (legacyState.ended !== null) break;
    const legacy = must(step(legacyState));
    const decided = must(decideEncounter(encounter));
    const advanced = must(advanceEncounter(decided.encounter));
    sameEvents =
      sameEvents &&
      JSON.stringify([...decided.events, ...advanced.events]) === JSON.stringify(legacy.events);
    sameDraws =
      sameDraws &&
      JSON.stringify([...decided.draws, ...advanced.draws]) === JSON.stringify(legacy.draws);
    sameState =
      sameState && JSON.stringify(advanced.encounter.scene) === JSON.stringify(legacy.state);
    steps += 1;
    encounter = advanced.encounter;
    legacyState = legacy.state;
  }
  return { steps, sameEvents, sameDraws, sameState };
}

function deadlineSetup() {
  const transaction = must(
    createTransactionState({
      instant: instantOf(BASE),
      drawKey: { low: 1, high: 2 },
      balances: [{ account: accountOf(1), amount: 20 }],
      resources: [],
    }),
  );
  const scheduled = must(
    scheduleEvent(emptyAgenda(), {
      eventId: factOf(900),
      instant: instantOf(BASE + 7),
      phase: "SETTLE_TRANSFERS",
    }),
  );
  return must(
    createVillageAdvanceState({
      instant: instantOf(BASE),
      transaction,
      agenda: scheduled.agenda,
      counters: [],
      paused: false,
    }),
  );
}

function deadlineRule(): VillageRule {
  return (entry) =>
    entry.eventId === factOf(900)
      ? {
          shocks: [
            {
              operationId: operationOf(1),
              account: accountOf(1),
              delta: -7,
              cause: null,
            },
          ],
        }
      : {};
}

function villageDeadline() {
  const advanced = must(advanceVillage(deadlineSetup(), instantOf(BASE + 7), deadlineRule()));
  const balance =
    advanced.state.transaction.balances.find((entry) => entry.account === accountOf(1))?.amount ??
    null;
  return {
    instant: advanced.state.instant,
    outcome: advanced.outcome.kind,
    processed: advanced.history.flatMap((record) => record.processed).length,
    issued: advanced.history.flatMap((record) => record.issued).length,
    balance,
  };
}

/** Observed evidence of the LAR-03 encounter case. */
export interface EncounterObservation {
  readonly whisper: ReturnType<typeof thirdEntersAfterWhisper>;
  readonly interruption: ReturnType<typeof interruptByUrgency>;
  readonly simultaneous: ReturnType<typeof enterAtSixUrgencyAtSeven>;
  readonly nine: ReturnType<typeof ninePeople>;
  readonly parity: ReturnType<typeof legacyParity>;
  readonly deadline: ReturnType<typeof villageDeadline>;
}

/** Builds the reproducible observation of the encounter case. */
export function observeEncounters(
  foundation: VillageFoundation = loadFoundation(),
): EncounterObservation {
  const loaded = presets();
  return {
    whisper: thirdEntersAfterWhisper(loaded, foundation),
    interruption: interruptByUrgency(loaded, foundation),
    simultaneous: enterAtSixUrgencyAtSeven(loaded, foundation),
    nine: ninePeople(foundation),
    parity: legacyParity(loaded, foundation),
    deadline: villageDeadline(),
  };
}

export { loadFoundation } from "./village-encounter-fixtures.ts";

/* v8 ignore start -- @preserve: command entry point, run by node scripts/eval/village-encounters.ts */
if (import.meta.main) {
  console.log(JSON.stringify(observeEncounters(), null, 2));
}
/* v8 ignore stop -- @preserve */
