/** Validate a private observation at its receipt, never at the end of the run. */
import { BP_SCALE } from "../domain/math.ts";
import {
  projectVillageArchive,
  type ProjectedClaim,
  type ProjectedNews,
  type VillageArchive,
} from "./archive.ts";
import type { ResidentId } from "./ids.ts";
import type { Experience, ValueTarget } from "./value-schema.ts";

function field(news: ProjectedNews, name: ProjectedClaim["attribute"]) {
  return news.claims.find((claim) => claim.attribute === name);
}

function matchesItem(news: ProjectedNews, observed: ProjectedClaim, target: ValueTarget) {
  const subject = observed.subject;
  const tag = target.kind === "IDEAL" ? 2 : 1;
  return (
    subject?.kind === "EVENT" &&
    subject.alias === news.occurrence &&
    field(news, "TERM")?.value === target.id &&
    field(news, "FLAG")?.value === tag
  );
}

function matches(news: ProjectedNews, observed: ProjectedClaim, target: ValueTarget) {
  const subject = observed.subject;
  if (target.kind === "PERSON")
    return subject?.kind === "RESIDENT" && subject.resident === target.id;
  if (target.kind === "HOME") return subject?.kind === "PLACE" && subject.place === target.id;
  return matchesItem(news, observed, target);
}

function readStimulus(news: ProjectedNews, row: Experience) {
  if (news.receipt.receivedAt !== row.at) return null;
  if (field(news, "COUNT")?.value !== row.cause) return null;
  const quote = row.axis === "EXCHANGE";
  const observed = field(news, quote ? "AMOUNT" : "VALUE");
  if (!observed || !matches(news, observed, row.target)) return null;
  if (observed.value < 0 || observed.value > (quote ? 4294967295 : BP_SCALE)) return null;
  return observed.value;
}

/** Read the recipient's local receipt alias. Technical ids and the hidden origin stay private. */
export function stimulusAt(archive: VillageArchive, resident: ResidentId, row: Experience) {
  const projected = projectVillageArchive(archive, {
    observer: { kind: "RESIDENT", resident },
    at: row.at,
  });
  if (!projected.ok) return null;
  const copy = projected.value.news[row.alias - 1];
  if (!copy || copy.alias !== row.alias) return null;
  return readStimulus(copy, row);
}
