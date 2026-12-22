/**
 * VID-04 evaluation with the two households of LAR-01 and one extra sibling.
 * Birth intervals and all role changes are synthetic scenario inputs.
 */
import {
  advanceLife,
  allocateVillageFact,
  createVillageFamily,
  createVillageLifeState,
  familyAt,
  hashState,
  parseVillageFamily,
  recordFamilyEvents,
  registerResident,
  SECONDS_PER_DAY,
  toInstant,
  type FamilyLink,
  type FamilyLinkKind,
  type Instant,
  type KinshipBond,
  type LifeSeedResident,
  type ResidentId,
  type ResidentIdentity,
  type Result,
  type VillageFamily,
  type VillageIdentityRegistry,
} from "@ai-fantasy/engine";
import { loadFoundation } from "./village-foundation.ts";

function value<T, E>(result: Result<T, E>): T {
  if (!result.ok) throw new Error(`Family fixture failed with ${JSON.stringify(result.error)}`);
  return result.value;
}

const YEAR = 365 * SECONDS_PER_DAY;
const START = value(toInstant(0));
const MOVE = value(toInstant(YEAR));

function lifeSeed(identity: ResidentIdentity): LifeSeedResident {
  const resident = identity.id;
  if (identity.bornAt !== null) {
    return { resident, birth: { certainty: "EXACT", instant: identity.bornAt } };
  }
  const centre = (resident === 3 || resident === 7 ? -62 : -35) * YEAR;
  const interval = {
    earliest: value(toInstant(centre - YEAR)),
    latest: value(toInstant(centre + YEAR)),
  };
  return { resident, birth: { certainty: "APPROXIMATE", interval } };
}

/** Open the common two-sibling cohort for VID-04 and PSI-04. */
export function openFamilyScenario() {
  const foundation = loadFoundation();
  const fact = value(allocateVillageFact(foundation.identities));
  const sibling = value(
    registerResident(fact.registry, {
      creationEvent: fact.id,
      bornAt: value(toInstant(-4 * YEAR)),
      family: foundation.households[0]?.id ?? null,
      childOrdinal: 2,
    }),
  );
  const residents = sibling.registry.residents.map(lifeSeed);
  const life = value(
    createVillageLifeState(foundation.calendar, sibling.registry, { residents }, START),
  );
  const resident = (id: number) => {
    const person = residents[id];
    if (person === undefined) throw new Error(`Missing resident ${id}`);
    return person.resident;
  };
  const bonds: KinshipBond[] = [
    { kind: "PARENT", parent: resident(0), child: sibling.id },
    { kind: "PARENT", parent: resident(1), child: sibling.id },
  ];
  const key = { low: 101, high: 202 };
  const ancestry = [...foundation.kinship, ...bonds];
  const family = value(createVillageFamily(life, { key, ancestry }));
  return { life, family, resident, sibling: sibling.id, registry: sibling.registry };
}

function facts(identities: VillageIdentityRegistry) {
  let current = identities;
  return () => {
    const next = value(allocateVillageFact(current));
    current = next.registry;
    return next.id;
  };
}

/** Independent role facts, with the first move scheduled on the initial anniversary. */
export function familyRoleChanges(input: ReturnType<typeof openFamilyScenario>) {
  const { resident } = input;
  const fact = facts(input.registry);
  const open = (kind: FamilyLinkKind, from: number, to: number, at: Instant): FamilyLink => ({
    kind,
    source: resident(from),
    target: resident(to),
    at,
    fact: fact(),
  });
  const end = (link: FamilyLink) =>
    ({ kind: "END", link: link.fact, fact: fact(), at: MOVE }) as const;
  const care = open("CARE", 5, 2, START);
  const shared = open("COHABITATION", 0, 2, START);
  const initial = [
    care,
    shared,
    open("ADOPTION", 4, 2, START),
    open("LEGAL_PARENT", 4, 2, START),
    open("COHABITATION", 1, input.sibling, START),
  ];
  const moved = [
    end(care),
    end(shared),
    open("CARE", 4, 2, MOVE),
    open("COHABITATION", 4, 2, MOVE),
  ];
  const cycle = open("ADOPTION", 2, 3, MOVE);
  return { initial, moved, cycle };
}

function summarizeVariation(family: VillageFamily, sibling: ResidentId) {
  return family.variation
    .filter(({ resident }) => resident === 2 || resident === sibling)
    .map(({ resident, novelty, rhythm }) => ({
      resident,
      novelty: { origin: novelty.origin, draw: novelty.receipt.outcome, value: novelty.value },
      rhythm: { origin: rhythm.origin, draw: rhythm.receipt.outcome, value: rhythm.value },
    }));
}

/** Compare a single batch with a reopened prefix and the same move one year later. */
export function observeFamily() {
  const input = openFamilyScenario();
  const { life, family, resident, sibling } = input;
  const { initial, moved, cycle } = familyRoleChanges(input);
  const next = value(advanceLife(life, MOVE));
  const continuous = value(recordFamilyEvents(next, family, [...initial, ...moved]));
  const prefix = value(recordFamilyEvents(life, family, initial));
  const saved = value(parseVillageFamily(JSON.parse(JSON.stringify(prefix)), life));
  const reopened = value(recordFamilyEvents(next, saved, moved));
  const rejected = recordFamilyEvents(next, reopened, [cycle]);
  return {
    residents: life.residents.length,
    before: familyAt(reopened, resident(2), value(toInstant(MOVE - 1))),
    after: familyAt(reopened, resident(2), MOVE),
    sibling: familyAt(reopened, sibling, MOVE),
    profiles: summarizeVariation(reopened, sibling),
    sameVariation: hashState(family.variation) === hashState(reopened.variation),
    rejection: rejected.ok ? null : rejected.error,
    continuous: hashState(continuous),
    reopened: hashState(reopened),
  };
}

if (import.meta.main) {
  console.log(JSON.stringify(observeFamily(), null, 2));
}
