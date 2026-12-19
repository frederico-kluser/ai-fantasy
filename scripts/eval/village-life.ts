/**
 * Reproducible life-course scenario of VID-01. It builds a synthetic campaign
 * with an exact-born resident whose eighteenth birthday falls inside an open
 * encounter, an approximate founder with an explicit interval and an undated
 * founder with a declared position, then observes events, transitions,
 * certainty, partition parity and the canonical state hash. No clock,
 * randomness, network or model is used.
 */
import {
  advanceLife,
  allocateVillageFact,
  createVillageLifeState,
  emptyVillageIdentity,
  hashState,
  lifeAgeAt,
  lifeCalendarEvents,
  lifePositionOf,
  parseCalendarSet,
  parseVillageLifeState,
  registerResident,
  toBp,
  type BirthImputation,
  type BirthInterval,
  type CalendarSet,
  type Instant,
  type LifeBirthInput,
  type LifeCalendarEvent,
  type LifePosition,
  type LifeSeedResident,
  type Result,
  type ResidentId,
  type VillageIdentityRegistry,
  type VillageLifeSeed,
  type VillageLifeState,
} from "@ai-fantasy/engine";

const SECONDS_PER_DAY = 86_400;
const MONTHS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] as const;
const EXACT_BIRTH_DAY = -17 * 365;
const APPROXIMATE_CENTRE_DAY = -14_600;

function instantOf(seconds: number): Instant {
  return seconds as Instant;
}

function day(dayNumber: number): Instant {
  return instantOf(dayNumber * SECONDS_PER_DAY);
}

function referenceCalendar(): CalendarSet {
  const parsed = parseCalendarSet({
    epoch: { date: { year: 1, month: 1, day: 1 }, calendarVersion: 1 },
    versions: [
      {
        id: 1,
        validFrom: 0,
        anchor: { year: 1, month: 1, day: 1 },
        months: [...MONTHS],
        suppressedBirthday: "NEXT_VALID_DAY",
      },
    ],
  });
  if (!parsed.ok) throw new Error(`invalid calendar fixture: ${parsed.error}`);
  return parsed.value;
}

function value<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(`scenario failed: ${String(result.error)}`);
  return result.value;
}

interface LifeCampaign {
  readonly calendar: CalendarSet;
  readonly identities: VillageIdentityRegistry;
  readonly seed: VillageLifeSeed;
}

function addResident(
  identities: VillageIdentityRegistry,
  bornAt: Instant | null,
  birth: LifeBirthInput,
  position?: LifePosition,
): { readonly identities: VillageIdentityRegistry; readonly seed: LifeSeedResident } {
  const fact = value(allocateVillageFact(identities));
  const registered = value(
    registerResident(fact.registry, {
      creationEvent: fact.id,
      bornAt,
      family: null,
      childOrdinal: null,
    }),
  );
  const resident = registered.id;
  const seed: LifeSeedResident =
    position === undefined ? { resident, birth } : { resident, birth, position };
  return { identities: registered.registry, seed };
}

function unknownPosition(): LifePosition {
  return {
    step: 7,
    stage: "ADULT",
    care: "NONE",
    capabilities: {
      selfCare: toBp(10_000),
      mobility: toBp(10_000),
      work: toBp(8000),
      cognition: toBp(10_000),
    },
  };
}

function campaign(): LifeCampaign {
  const calendar = referenceCalendar();
  let identities = emptyVillageIdentity(calendar.epoch);
  const residents: LifeSeedResident[] = [];
  const exact = addResident(identities, day(EXACT_BIRTH_DAY), {
    certainty: "EXACT",
    instant: day(EXACT_BIRTH_DAY),
  });
  identities = exact.identities;
  residents.push(exact.seed);
  const centre = day(APPROXIMATE_CENTRE_DAY);
  const interval: BirthInterval = {
    earliest: instantOf(centre - 100),
    latest: instantOf(centre + 100),
  };
  const approximate = addResident(identities, null, { certainty: "APPROXIMATE", interval });
  identities = approximate.identities;
  residents.push(approximate.seed);
  const unknown = addResident(identities, null, { certainty: "UNKNOWN" }, unknownPosition());
  identities = unknown.identities;
  residents.push(unknown.seed);
  return { calendar, identities, seed: { residents } };
}

function startLife(target: LifeCampaign, at: Instant): VillageLifeState {
  return value(createVillageLifeState(target.calendar, target.identities, target.seed, at));
}

function advance(state: VillageLifeState, at: Instant): VillageLifeState {
  return value(advanceLife(state, at));
}

function advanceCuts(state: VillageLifeState, cuts: readonly Instant[]): VillageLifeState {
  return cuts.reduce((current, at) => advance(current, at), state);
}

function eventsOfResident(
  events: readonly LifeCalendarEvent[],
  resident: ResidentId,
): readonly LifeCalendarEvent[] {
  return events.filter((event) => event.resident === resident);
}

/** Observed evidence of the synthetic life course. */
export interface LifeObservation {
  readonly residents: number;
  readonly encounter: {
    readonly events: readonly LifeCalendarEvent[];
    readonly transitions: number;
    readonly stage: string;
    readonly care: string;
  };
  readonly approximate: {
    readonly interval: BirthInterval;
    readonly imputation: BirthImputation;
    readonly ageYears: number | null;
    readonly ageCertainty: string | null;
    readonly transitionCertainty: string | null;
  };
  readonly unknown: {
    readonly ageYears: number | null;
    readonly events: number;
    readonly stage: string;
    readonly transitions: number;
  };
  readonly partitionParity: boolean;
  readonly canonicalRoundTrip: boolean;
  readonly hash: string;
}

function observeEncounter(initial: VillageLifeState): LifeObservation["encounter"] {
  const exactId = 0 as ResidentId;
  const events = eventsOfResident(value(lifeCalendarEvents(initial, day(360), day(370))), exactId);
  const during = advance(initial, day(365));
  const after = advance(during, day(370));
  const position = lifePositionOf(after, exactId);
  return {
    events,
    transitions: after.residents[exactId]?.transitions.length ?? 0,
    stage: position?.stage ?? "UNKNOWN",
    care: position?.care ?? "UNKNOWN",
  };
}

function observeApproximate(initial: VillageLifeState): LifeObservation["approximate"] {
  const id = 1 as ResidentId;
  const birth = initial.residents[id]?.birth;
  if (birth?.certainty !== "APPROXIMATE") throw new Error("approximate fixture missing");
  const events = value(lifeCalendarEvents(initial, day(3649), day(3651)));
  const transition = events.find(({ kind }) => kind === "TRANSITION");
  const age = value(lifeAgeAt(initial, id, instantOf(0)));
  return {
    interval: birth.interval,
    imputation: birth.imputation,
    ageYears: age?.years ?? null,
    ageCertainty: age?.certainty ?? null,
    transitionCertainty: transition?.certainty ?? null,
  };
}

function observeUnknown(initial: VillageLifeState): LifeObservation["unknown"] {
  const id = 2 as ResidentId;
  const future = advance(initial, day(365 * 50));
  const events = eventsOfResident(
    value(lifeCalendarEvents(initial, day(365 * 49), day(365 * 50))),
    id,
  );
  const age = value(lifeAgeAt(initial, id, instantOf(0)));
  return {
    ageYears: age?.years ?? null,
    events: events.length,
    stage: lifePositionOf(future, id)?.stage ?? "UNKNOWN",
    transitions: future.residents[id]?.transitions.length ?? 0,
  };
}

function observePartition(
  initial: VillageLifeState,
): Pick<LifeObservation, "partitionParity" | "canonicalRoundTrip" | "hash"> {
  const continuous = advance(initial, day(365 * 50));
  const parted = advanceCuts(initial, [day(365), day(365 * 13), day(365 * 50)]);
  const roundTrip = parseVillageLifeState(JSON.parse(JSON.stringify(continuous)));
  return {
    partitionParity: hashState(continuous) === hashState(parted),
    canonicalRoundTrip: roundTrip.ok && hashState(roundTrip.value) === hashState(continuous),
    hash: hashState(continuous),
  };
}

/** Builds the reproducible observation of the synthetic life course. */
export function observeLifeCourse(): LifeObservation {
  const initial = startLife(campaign(), instantOf(0));
  return {
    residents: initial.residents.length,
    encounter: observeEncounter(initial),
    approximate: observeApproximate(initial),
    unknown: observeUnknown(initial),
    ...observePartition(initial),
  };
}

/* v8 ignore start -- @preserve: command entry point, run by node scripts/eval/village-life.ts */
if (import.meta.main) {
  console.log(JSON.stringify(observeLifeCourse(), null, 2));
}
/* v8 ignore stop -- @preserve */
