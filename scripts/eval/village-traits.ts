/** Two childhoods, an equal-environment control and the exact replay of a saved school day. */
import {
  advanceLife,
  formVillageTraits,
  hashState,
  indexVillageEpisodes,
  parseVillageArchive,
  parseVillageFamily,
  parseVillageLifeState,
  recordFamilyEvents,
  SECONDS_PER_DAY,
  toInstant,
  type ResidentId,
  type VillageFamily,
  type VillageLifeState,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { must } from "./village-encounter-fixtures.ts";
import { familyRoleChanges, openFamilyScenario } from "./village-family.ts";
import { emptyJournal, teach, type Journal } from "./village-traits-journal.ts";

const YEAR = SECONDS_PER_DAY * 365;
const MOVE = must(toInstant(6 * YEAR));
const ADULT = must(toInstant(20 * YEAR));
const FIRST = MOVE - SECONDS_PER_DAY + 8 * 3600;
const NEXT = MOVE + 9 * 3600;
const checkpoint = z.strictObject({
  life: z.unknown(),
  family: z.unknown(),
  archive: z.unknown(),
  impressions: z.array(z.unknown()),
  experiences: z.array(z.unknown()),
});

interface Home {
  readonly life: VillageLifeState;
  readonly family: VillageFamily;
}

function restore(raw: unknown) {
  const input = checkpoint.parse(raw);
  const life = must(parseVillageLifeState(input.life));
  const family = must(parseVillageFamily(input.family, life));
  const archive = must(parseVillageArchive(input.archive));
  const { impressions, experiences } = input;
  return { life, family, archive, impressions, experiences };
}

function read(home: Home, journal: Journal, resident: ResidentId) {
  const { family, life } = home;
  const { archive, impressions, experiences } = journal;
  const episodes = must(indexVillageEpisodes(archive, { formatVersion: 1, impressions }));
  const formation = must(
    formVillageTraits(
      { life, family, episodes },
      {
        formatVersion: 1,
        resident,
        experiences,
      },
    ),
  );
  const { tendency, fixed, changes } = formation.tracks.empathy;
  return {
    hash: hashState({ family, life, archive, impressions, experiences, formation }),
    variation: formation.sensitivities,
    outcome: { tendency, fixed, changes },
  };
}

function routes(input: ReturnType<typeof openFamilyScenario>) {
  const roles = familyRoleChanges(input);
  const moved = roles.moved.map((row) => ({ ...row, at: MOVE }));
  const initial = must(recordFamilyEvents(input.life, input.family, roles.initial));
  const life = must(advanceLife(input.life, must(toInstant(MOVE - 1))));
  const family = must(recordFamilyEvents(life, initial, []));
  const adult = must(advanceLife(input.life, ADULT));
  const all = must(recordFamilyEvents(adult, input.family, [...roles.initial, ...moved]));
  return { prefix: { life, family }, final: { life: adult, family: all }, moved };
}

/** The two children hear precisely one lesson from the same non-caregiving adult. */
function equalEnvironment(input: ReturnType<typeof openFamilyScenario>, home: Home) {
  const teacher = input.resident(3);
  const first = input.resident(2);
  const second = input.sibling;
  const one = (student: ResidentId) =>
    read(home, teach(emptyJournal(), student, teacher, FIRST, 1), student);
  return { first: one(first).outcome.tendency, second: one(second).outcome.tendency };
}

function compareRoutes(
  input: ReturnType<typeof openFamilyScenario>,
  paths: ReturnType<typeof routes>,
) {
  const student = input.resident(2);
  const written = teach(emptyJournal(), student, input.resident(5), FIRST, 25);
  const saved = read(paths.prefix, written, student).hash;
  const prefix = restore(JSON.parse(JSON.stringify({ ...paths.prefix, ...written })));
  const rebuilt = read(prefix, prefix, student).hash;
  const life = must(advanceLife(prefix.life, ADULT));
  const family = must(recordFamilyEvents(life, prefix.family, paths.moved));
  const resume = teach(prefix, student, input.resident(4), NEXT, 25);
  const reopened = read({ life, family }, resume, student).hash;
  const full = teach(written, student, input.resident(4), NEXT, 25);
  const taught = read(paths.final, full, student);
  // The first eight lessons precede 6,000. Day one therefore contributes 17.
  const withExtra = (count: number) =>
    read(paths.final, teach(written, student, input.resident(4), NEXT, count), student);
  const threshold = { at29: withExtra(12).outcome.fixed, at30: withExtra(13).outcome.fixed };
  const continuous = taught.hash;
  const firstDivergence =
    saved !== rebuilt ? [0, MOVE - 1] : continuous !== reopened ? [MOVE, ADULT] : null;
  return { saved, rebuilt, reopened, continuous, firstDivergence, threshold, taught };
}

/** Compare family sensitivities, recent tendencies and adult values from verified documents. */
export function observeFormation() {
  const input = openFamilyScenario();
  const paths = routes(input);
  const { taught, ...hashes } = compareRoutes(input, paths);
  const untaught = read(paths.final, emptyJournal(), input.resident(2));
  const sibling = read(paths.final, emptyJournal(), input.sibling);
  return {
    initial: hashState({ life: input.life, family: input.family }),
    ...hashes,
    sameVariation: hashState(taught.variation) === hashState(untaught.variation),
    sameEnvironment: equalEnvironment(input, paths.prefix),
    taught: taught.outcome,
    untaught: untaught.outcome,
    sibling: sibling.outcome,
  };
}

if (import.meta.main) {
  console.log(JSON.stringify(observeFormation(), null, 2));
}
