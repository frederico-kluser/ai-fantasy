/** Explicit terminal shocks and attempted evictions at the same boundary (VID-06, LAR-05). */
import { itemAt } from "../domain/lookup.ts";
import { err, ok } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { recordFamilyEvents } from "./family.ts";
import { evictResident } from "./housing.ts";
import type { VillageFactId } from "./ids.ts";
import { advanceLife } from "./life.ts";
import { mortalityAt } from "./mortality.ts";
import type { VillagePopulation } from "./population.ts";
import type { Attempt, YearState } from "./year-types.ts";

function losses(world: VillagePopulation, state: YearState, at: Instant): Attempt<YearState> {
  const life = advanceLife(world.life, at);
  if (!life.ok) return err({ code: "INVALID_SHOCK", detail: life.error.code });
  const family = recordFamilyEvents(life.value, world.family, []);
  if (!family.ok) return err({ code: "INVALID_SHOCK", detail: family.error.code });
  const ctx = {
    foundation: world.foundation,
    life: life.value,
    family: family.value,
    housing: state.housing,
    ledger: state.ledger,
  };
  const deaths = [...state.deaths],
    estates = [...state.estates];
  let archive = state.archive;
  for (const resident of [0, 1]) {
    const plan = {
      formatVersion: 1,
      resident,
      key: world.request.key,
      fact: 80000 + resident,
      episodes: [],
      activities: [],
      payments: [],
      messages: [],
      witnesses: [],
      shocks: [{ at, cause: "DISASTER", fact: 81000 + resident }],
    };
    const exit = mortalityAt({ ...ctx, archive }, plan, at);
    if (!exit.ok) return err({ code: "INVALID_SHOCK", detail: exit.error.code });
    const { terminal, estate } = exit.value;
    if (!terminal || !estate) return err({ code: "INVALID_SHOCK" });
    deaths.push(terminal);
    estates.push(estate);
    archive = exit.value.archive;
  }
  const dead = new Set(deaths.map((d) => d.resident));
  const people = state.people.filter((p) => !dead.has(p.resident));
  return ok({ ...state, archive, estates, deaths, people });
}

type Changes = { state: YearState; evictions: string[] };
/** Failed petitions are measured refusals. No eviction is assumed to have taken place. */
export function disaster(
  world: VillagePopulation,
  state: YearState,
  at: Instant,
): Attempt<Changes> {
  if (state.density !== "CRISIS" || state.day !== 120) return ok({ state, evictions: [] });
  const affected = losses(world, state, at);
  if (!affected.ok) return affected;
  const evictions: string[] = [];
  let housing = state.housing;
  for (const id of [2, 3]) {
    const { resident, home: place } = itemAt(world.people, id);
    const requester = itemAt(world.people, id + 4).resident;
    const response = evictResident(world.foundation, housing, {
      fact: (82000 + id) as VillageFactId,
      requester,
      resident,
      place,
      effectiveAt: at,
    });
    evictions.push(response.ok ? "EVICTED" : response.error.code);
    if (response.ok) housing = response.value.housing;
  }
  return ok({ state: { ...affected.value, housing }, evictions });
}
