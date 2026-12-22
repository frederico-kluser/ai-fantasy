/** E1's controlled retraction using the existing dialogue rules and LAR-03. */
import {
  createScene,
  createSlice,
  endSlice,
  hashState,
  openEncounter,
  sceneHash,
  SECONDS_PER_DAY,
  TICK_SECONDS,
  type DrawRecord,
  type Fact,
  type FactCopy,
  type EncounterState,
  type VillageFoundation,
  type VillageVisits,
} from "@ai-fantasy/engine";

import {
  advanceRaw,
  CHAT,
  decideWith,
  factOf,
  instantOf,
  must,
  presets,
  residentOf,
  SQUARE,
} from "./village-encounter-fixtures.ts";

const START = 15 * SECONDS_PER_DAY + 37_800;
const MEETING = factOf(2025);
const SEEDS = { castSeed: 11, sceneSeed: 23 };
const LOADED = presets();

function castHistory() {
  return must(
    createScene(LOADED, {
      seeds: SEEDS,
      cast: {
        characters: [
          { archetype: "protector", identity: { name: "A" } },
          { archetype: "bohemian", identity: { name: "B" } },
          { archetype: "merchant", identity: { name: "C" } },
        ],
        bonds: [
          { a: 0, b: 1, archetype: "old_friends" },
          {
            a: 0,
            b: 2,
            archetype: "acquaintances",
            events: [{ event: "violent_fight", author: 0 }],
          },
        ],
      },
      place: "public_square",
      weather: "clear",
      startMinute: 630,
    }),
  );
}

function atSquare(foundation: VillageFoundation, visits: VillageVisits) {
  const history = castHistory();
  const campaign = must(endSlice(history.state, { hours: 0, together: [] }));
  const slice = must(
    createSlice(
      LOADED,
      campaign,
      {
        participants: [0, 1],
        player: 0,
        control: "MANUAL",
        place: "public_square",
        weather: "clear",
        startMinute: 630,
        positions: [
          { x: 3, y: 1 },
          { x: 4, y: 1 },
        ],
      },
      SEEDS.sceneSeed,
    ),
  );
  const opened = must(
    openEncounter({
      foundation,
      visits,
      meetingId: MEETING,
      at: instantOf(START),
      scene: slice.state,
    }),
  );
  const { groups, place } = opened.projection;
  if (place !== SQUARE || groups.cast[0] !== residentOf(0) || groups.cast[1] !== residentOf(1)) {
    throw new Error("unexpected E1 cast or place");
  }
  return { opened, setupDraws: hashState([history.draws, slice.draws]) };
}

function episodeOf(encounter: EncounterState) {
  const episode = encounter.scene.facts.find(
    (fact) => fact.kind === "HISTORY" && fact.event === "violent_fight",
  );
  if (episode === undefined) throw new Error("missing generated E1 history");
  return episode;
}

function emit(state: EncounterState, episode: Fact, denial: boolean) {
  return decideWith(state, {
    ...CHAT,
    act: "TELL",
    topic: { type: "EVENT", fact: episode.id },
    isFalse: denial,
  });
}

function finish(decision: ReturnType<typeof emit>) {
  const completed = advanceRaw(decision.encounter, []);
  if (completed.outcome.kind !== "COMPLETED") throw new Error("unfinished E1 speech");
  return {
    state: completed.encounter,
    draws: [...decision.draws, ...completed.draws],
  };
}

function receiptsOf(encounter: EncounterState) {
  return encounter.archive.news.map(({ id, occurrence, receipt, perception }) => ({
    id,
    occurrence,
    resident: receipt.resident,
    at: receipt.receivedAt,
    perspective: perception.perspective,
  }));
}

function interruptionOf(emitted: EncounterState) {
  const interrupted = advanceRaw(emitted, [{ kind: "URGENCY", eventId: 2026, instant: START + 7 }]);
  const { encounter, outcome } = interrupted;
  if (outcome.kind !== "INTERRUPTED") throw new Error("missing E1 interruption");
  return {
    at: outcome.at,
    plannedSeconds: emitted.nextInstant - emitted.instant,
    eventId: outcome.eventId,
    executedTicks: outcome.executedTicks,
    completedSeconds: outcome.executedTicks * TICK_SECONDS,
    bodySeconds: outcome.bodySeconds,
    cancelledTicks: outcome.cancelledTicks,
    nextInstant: encounter.nextInstant,
    pending: encounter.pending,
    facts: encounter.facts,
    receipts: receiptsOf(encounter),
    beliefs: beliefsOf(encounter, episodeOf(encounter)),
  };
}

function knownOffenders(copy: FactCopy | undefined, episode: Fact) {
  if (copy?.belief !== undefined) return copy.belief.offenders;
  if (copy?.perspective !== "DIRECT" || copy.detailsFaded) return [];
  return copy.falseOffenders ?? episode.offenders;
}

function beliefsOf(state: EncounterState, episode: Fact) {
  const receipts = receiptsOf(state);
  const members = [...state.scene.characters, ...state.scene.offstage];
  return members
    .sort((a, b) => a.id - b.id)
    .map(({ id, memories }) => {
      const copy = memories.find((item) => item.fact === episode.id);
      const belief = copy?.belief;
      return {
        resident: id,
        perspective: copy?.perspective ?? null,
        standing: belief?.standing ?? null,
        offenders: knownOffenders(copy, episode),
        strength: belief?.strength ?? null,
        heardAt: belief?.evidence.map((entry) => entry.heardAt) ?? [],
        receipts: receipts
          .filter((receipt) => receipt.resident === residentOf(id))
          .map((item) => item.id),
      };
    });
}

function prefixOf(state: EncounterState, setupDraws: string, draws: readonly DrawRecord[]) {
  return hashState({
    scene: sceneHash(state.scene),
    instant: state.instant,
    archive: state.archive,
    facts: state.facts,
    pending: state.pending,
    nextInstant: state.nextInstant,
    setupDraws,
    draws,
  });
}

function exchange(foundation: VillageFoundation, visits: VillageVisits, delivered: boolean) {
  const { opened, setupDraws } = atSquare(foundation, visits);
  const episode = episodeOf(opened);
  const denial = emit(opened, episode, true);
  const first = finish(denial);
  const prefix = prefixOf(first.state, setupDraws, first.draws);
  const correction = delivered ? finish(emit(first.state, episode, false)) : null;
  const end = correction?.state ?? first.state;
  return { opened, setupDraws, episode, denial, first, prefix, correction, end };
}

/** Reproduce the speech ledger for private review without changing the monthly state. */
export function monthSpeechArchive(
  foundation: VillageFoundation,
  visits: VillageVisits,
  delivered: boolean,
) {
  return exchange(foundation, visits, delivered).end.archive;
}

/** Exercise both E1 controls using only the engine's reported memories and interruption records. */
export function monthEncounter(
  foundation: VillageFoundation,
  visits: VillageVisits,
  delivered: boolean,
) {
  const { opened, setupDraws, episode, denial, first, prefix, correction, end } = exchange(
    foundation,
    visits,
    delivered,
  );
  return {
    meetingId: opened.projection.meetingId,
    place: opened.projection.place,
    at: opened.projection.at,
    delivered,
    prefix,
    prefixAt: first.state.instant,
    interventionAt: first.state.nextInstant,
    finalAt: end.instant,
    episode,
    facts: end.facts.filter((fact) => fact.kind === "ACT"),
    receipts: receiptsOf(end),
    beliefs: beliefsOf(end, episode),
    draws: { setup: setupDraws, first: first.draws, correction: correction?.draws ?? [] },
    nextRng: end.scene.rng,
    interruption: interruptionOf(denial.encounter),
  };
}
