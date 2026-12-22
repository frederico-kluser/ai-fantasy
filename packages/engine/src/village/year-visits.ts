/** A fixed opportunity for a visit is distinct from allocating the two attention slots. */
import { itemAt } from "../domain/lookup.ts";
import { err, ok } from "../domain/result.ts";
import { indexVillageContacts, type ContactDecision } from "./contacts.ts";
import { indexVillageEpisodes } from "./episodes.ts";
import type { ResidentId } from "./ids.ts";
import type { VillagePopulation } from "./population.ts";
import { parseVillageVisits } from "./visits-schema.ts";
import type { Attempt, Clock, Intentions, Meeting, Panel } from "./year-types.ts";

function attendants(clock: Clock) {
  const live = clock.state.people;
  const start = clock.start % live.length;
  return [...live.slice(start), ...live.slice(0, start)]
    .slice(0, clock.count)
    .map((person) => person.resident)
    .sort((a, b) => a - b);
}

function bindings(world: VillagePopulation, clock: Clock, group: readonly ResidentId[]) {
  const live = new Set(clock.state.people.map((p) => p.resident));
  const kin = world.foundation.kinship
    .filter((k) => live.has(k.parent) && live.has(k.child))
    .map(({ parent, child }) => ({ resident: parent, contact: child, since: 0 }));
  const resident = itemAt(group, 0);
  const outsider = clock.state.people.find((p) => !group.includes(p.resident));
  const contact = outsider?.resident ?? itemAt(group, 1);
  const tasks = [{ resident, contact, since: 0, eventId: itemAt(clock.phases, 3), revision: 1 }];
  return { formatVersion: 1, at: clock.at, kin, tasks };
}

export function perceive(world: VillagePopulation, clock: Clock): Attempt<Panel> {
  if (clock.count === 0) return ok({ group: [], index: null });
  const group = attendants(clock);
  const { foundation } = world;
  const stays = group.map((resident, i) => ({
    resident,
    activity: "VISIT",
    eventId: 100000 + clock.state.day * 100 + i,
    place: world.square,
    from: clock.at,
    until: clock.at + 3600,
  }));
  const visits = parseVillageVisits({ ...world.visits, stays }, foundation);
  const episodes = indexVillageEpisodes(clock.state.archive);
  if (!visits.ok || !episodes.ok) return err({ code: "INVALID_CONTACTS" });
  const context = {
    foundation,
    visits: visits.value,
    episodes: episodes.value,
    agenda: clock.state.agenda,
  };
  const index = indexVillageContacts(context, bindings(world, clock, group));
  if (!index.ok) return err({ code: "INVALID_CONTACTS", detail: index.error.code });
  return ok({ group, index: index.value });
}

function arbitrate(choices: readonly ContactDecision[]) {
  const used = new Set<number>();
  const encounters: Meeting[] = [];
  for (const { fact } of choices) {
    const { kind, contact, resident } = fact;
    if (kind !== "APPROACH" || contact === null) continue;
    if (used.has(resident) || used.has(contact)) continue;
    used.add(resident);
    used.add(contact);
    encounters.push([resident, contact]);
  }
  return encounters;
}

/** Codes 0, 1 and 2 respectively mean recovery, a shift and household care. */
function duties(world: VillagePopulation, clock: Clock) {
  const weekday = clock.state.day % 7;
  return clock.state.people.map(({ resident, streak }) => {
    if (streak >= 3) return 0;
    const person = itemAt(world.people, resident);
    if (person.occupation === "CHILD") return 0;
    return person.workplace !== null && weekday < 5 ? 1 : 2;
  });
}

export function decide(world: VillagePopulation, clock: Clock, panel: Panel): Attempt<Intentions> {
  const choices: ContactDecision[] = [];
  let rejected = 0,
    inspected = 0;
  for (const resident of panel.group) {
    const request = { resident, key: world.request.key, cause: clock.state.day };
    const result = panel.index?.choose(request);
    if (!result?.ok) return err({ code: "INVALID_CONTACTS" });
    const { decision } = result.value;
    choices.push(decision);
    inspected += result.value.inspected;
    rejected += decision.options.filter((o) => o.weight === 0).length;
  }
  return ok({
    choices,
    rejected,
    inspected,
    encounters: arbitrate(choices),
    turns: duties(world, clock),
  });
}
