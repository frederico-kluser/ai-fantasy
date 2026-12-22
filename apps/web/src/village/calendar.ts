/** The fixed-cohort calendar executor. VIL-04 can implement another version behind this boundary. */
import {
  advanceLife,
  ageInYears,
  canonicalize,
  err,
  generateVillagePopulation,
  hashState,
  measureVillagePopulation,
  ok,
  populationPreset,
  type Instant,
  type Result,
  type VillageLifeState,
  type VillagePopulation,
  type VillageStorageBlock,
} from "@ai-fantasy/engine";
import { z } from "zod";
import { dayLabel, nextCut } from "./clock.ts";
import {
  clockSchema,
  digest,
  setupSchema,
  type VillageClock,
  type VillageIssue,
  type VillageSetup,
  type VillageView,
} from "./protocol.ts";

const checkpoint = z.strictObject({
  formatVersion: z.literal(1),
  profile: z.literal("FOUNDING_LIFE"),
  config: setupSchema,
  block: digest,
  clock: clockSchema,
  hash: digest,
});

/** Private worker state. It can only be made current by a checked publish or read. */
export interface CalendarState {
  readonly config: VillageSetup;
  readonly world: VillagePopulation;
  readonly life: VillageLifeState;
  readonly clock: VillageClock;
}

type Outcome = Result<CalendarState, VillageIssue>;

/** Begin at the population epoch using the development preset and the operator's overrides. */
export function foundVillage(config: VillageSetup): Outcome {
  const preset = populationPreset(config.population, { low: config.seed, high: 70 });
  const world = generateVillagePopulation({
    ...preset,
    parentsPerChild: config.parents,
    homeCapacity: config.capacity,
  });
  if (!world.ok) return err(world.error.code === "INSUFFICIENT_HOUSING" ? "CAPACITY" : "CONFIG");
  return ok({
    config,
    world: world.value,
    life: world.value.life,
    clock: { from: 0, at: 0, target: 0 },
  });
}

function position(state: CalendarState, clock: VillageClock): Outcome {
  const life = advanceLife(state.life, clock.at as Instant);
  return life.ok ? ok({ ...state, clock, life: life.value }) : err("DAMAGED");
}

/** Prepare at most one fixed-size cut, with a stable start for its progress denominator. */
export function advanceCalendar(state: CalendarState, date: string | null): Outcome {
  const cut = nextCut(state.life.calendar, state.clock, date);
  return cut ? position(state, cut) : err("DATE");
}

function history(state: CalendarState) {
  const { config, clock, world, life } = state;
  const block = world.block;
  const hash = hashState({ block, life, clock });
  return { formatVersion: 1, profile: "FOUNDING_LIFE", config, block, clock, hash };
}

/** The payload contains replay inputs and the expected logical hash, with no presentation text. */
export function calendarPayload(state: CalendarState): string {
  return canonicalize(history(state));
}

function readCheckpoint(payload: string) {
  try {
    return checkpoint.safeParse(JSON.parse(payload));
  } catch {
    return null;
  }
}

/** Regenerate and compare the full checkpoint. Invalid or future codecs cannot replace a cut. */
export function restoreCalendar(block: VillageStorageBlock): Outcome {
  const parsed = readCheckpoint(block.payload);
  if (!parsed?.success) return err("DAMAGED");
  const { config, clock } = parsed.data;
  if ((block.revision === 1) !== (clock.at === 0)) return err("DAMAGED");
  const source = foundVillage(config);
  if (!source.ok) return err("DAMAGED");
  const cut = position(source.value, clock);
  if (!cut.ok || calendarPayload(cut.value) !== block.payload) return err("DAMAGED");
  return cut;
}

function roster({ world, life }: CalendarState) {
  return world.people.map(({ resident, nameId }) => {
    const row = life.residents[resident];
    if (row?.birth.certainty !== "EXACT") throw new Error("Missing founder");
    const age = ageInYears(life.calendar, row.birth.instant, life.instant);
    if (!age.ok) throw new Error("Invalid founder date");
    return { resident, nameId, age: age.value, stage: row.position.stage };
  });
}

/** Public inspector projection. No seed stream, private claims, plans or account balances. */
export function calendarView(state: CalendarState, block: VillageStorageBlock): VillageView {
  const { world, clock, config } = state;
  const counts = measureVillagePopulation(world, { formatVersion: 1, until: clock.at, events: [] });
  if (!counts.ok) throw new Error("Invalid population exposure");
  return {
    config,
    campaign: block.campaign,
    revision: block.revision,
    block: world.block,
    hash: history(state).hash,
    ...clock,
    calendar: state.life.calendar,
    date: dayLabel(state.life.calendar, clock.at),
    targetDate: dayLabel(state.life.calendar, clock.target),
    homes: world.foundation.households.length,
    workshops: world.workshops.length,
    workers: world.request.workers,
    personDays: counts.value.residents.personDays,
    people: roster(state),
  };
}
