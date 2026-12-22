/** Authorized private impressions for the PSI-05 controls. */
import {
  emptyVillageArchive,
  type ArchiveSubject,
  type VillageArchive,
} from "../../src/village/archive.ts";
import { formVillageTraits } from "../../src/village/formation.ts";
import { value } from "./village.ts";
import {
  factInput,
  factNewsSource,
  field,
  newsInput,
  recordFactOk,
  recordNewsOk,
  residentReader,
} from "./village-archive.ts";
import { placeId, residentId } from "./village-foundation.ts";
import { upbringing } from "./village-traits.ts";

export const ring = { kind: "OBJECT", id: 7 };
export const home = { kind: "HOME", id: 0 };
export const father = { kind: "PERSON", id: 2 };
export const ideal = { kind: "IDEAL", id: 1 };

export function experience(axis: string, score: number, target = ring) {
  return { axis, score, target };
}
export type Observation = ReturnType<typeof experience>;

function subject(target: typeof ring): ArchiveSubject {
  if (target.kind === "PERSON") return { kind: "RESIDENT", resident: residentId(target.id) };
  if (target.kind === "HOME") return { kind: "PLACE", place: placeId(target.id) };
  return { kind: "SELF" };
}

function perceive(
  archive: VillageArchive,
  row: Observation,
  alias: number,
  recipient: number,
  at: number,
) {
  const { target, axis, score } = row;
  const common = { subject: subject(target), readers: [residentReader(recipient)], visibleAt: at };
  const entry = recordFactOk(
    archive,
    factInput({
      occurredAt: at,
      fields: [
        field({ ...common, attribute: "COUNT", value: 1000 + alias }),
        field({ ...common, attribute: "TERM", value: target.id }),
        field({ ...common, attribute: "FLAG", value: target.kind === "IDEAL" ? 2 : 1 }),
        field({ ...common, attribute: axis === "EXCHANGE" ? "AMOUNT" : "VALUE", value: score }),
      ],
    }),
  );
  const source = factNewsSource(entry.fact.id, "DIRECT", at);
  return recordNewsOk(entry.archive, newsInput({ source, recipient, receivedAt: at })).archive;
}

export function history(rows: Observation[], recipient = 0, base = 100) {
  const { context, document } = upbringing([], base + 2000);
  const formation = value(formVillageTraits(context, document));
  let archive = emptyVillageArchive();
  const experiences = [];
  for (const [index, row] of rows.entries()) {
    const alias = index + 1;
    archive = perceive(archive, row, alias, recipient, base + alias);
    experiences.push({
      at: base + alias,
      alias,
      axis: row.axis,
      target: row.target,
      cause: 1000 + alias,
    });
  }
  return {
    context: { formation, archive },
    document: { formatVersion: 1, resident: 0, experiences },
  };
}

export function eightGifts(target = ring) {
  return Array.from({ length: 8 }, () => experience("ATTACHMENT", 10000, target));
}
export const food = {
  beneficiary: 0,
  dimension: "FOOD",
  cause: 10,
  before: 10000,
  after: 2000,
  weight: 10000,
};
export const care = {
  beneficiary: 1,
  dimension: "CARE",
  cause: 11,
  before: 6000,
  after: 0,
  weight: 10000,
};
export const options = {
  formatVersion: 1,
  from: 120,
  until: 180,
  available: true,
  lowerDeficit: 10000,
  floor: 0,
  curve: "LINEAR",
  cost: 0,
  promise: null,
};
export const alone = { ...options, benefits: [food] };
export const share = { ...options, benefits: [{ ...food, after: 3000 }, care] };

export function bereavement(archive: VillageArchive) {
  const common = { subject: subject(father), readers: [residentReader(0)], visibleAt: 1500 };
  const entry = recordFactOk(
    archive,
    factInput({
      kind: "DEATH",
      occurredAt: 1500,
      participants: [2],
      fields: [field({ ...common, attribute: "FLAG", value: 1 })],
    }),
  );
  const source = factNewsSource(entry.fact.id, "DIRECT", 1500);
  return recordNewsOk(entry.archive, newsInput({ source, recipient: 0, receivedAt: 1500 })).archive;
}
