/** A named declaration, a stronger conflicting report and two private alternatives. */
import { indexVillageClaims } from "../../src/village/claims.ts";
import { formVillageTraits } from "../../src/village/formation.ts";
import { value } from "./village.ts";
import { paymentClaims } from "./village-claims.ts";
import { upbringing } from "./village-traits.ts";

export const first = { id: 1, kind: "ATTRIBUTE", path: [1] };
export const second = { id: 2, kind: "ATTRIBUTE", path: [1, 0] };
export const cycle = { id: 3, kind: "ATTRIBUTE", path: [1, 0, 1] };
export const ask = { id: 4, kind: "ASK", path: [1] };
export const wait = { id: 5, kind: "WAIT" };
export const request = {
  formatVersion: 1,
  resident: 0,
  at: 100,
  proposition: 7,
  perceptiveness: 8000,
  intelligence: 8000,
  selfConfidence: 5000,
  limit: 64,
  requests: [first],
};

export function observer(
  data: ReturnType<ReturnType<typeof paymentClaims>["snapshot"]>,
  at = 100,
  resident = 0,
  distrust = false,
) {
  const { archive, document, impressions } = data;
  const claims = value(indexVillageClaims(archive, document, impressions));
  const prior = upbringing(distrust ? [{ at, signal: -10000 }] : [], at, resident);
  const experiences = prior.document.experiences.map((row) => ({ ...row, trait: "trustInOthers" }));
  const formation = value(formVillageTraits(prior.context, { ...prior.document, experiences }));
  return { claims, formation };
}

export function contradiction(diagnosis: "LIE" | "MISTAKE" = "LIE") {
  const book = paymentClaims();
  book.tell(book.witness(1), 0, { diagnosis });
  book.tell(book.witness(2), 0, { version: 2, trust: 10_000 });
  return book.snapshot();
}

export function relay() {
  const book = paymentClaims();
  const source = book.witness(2);
  const message = book.tell(source, 1);
  book.tell(message, 0, { cue: "CITED" });
  return book.snapshot();
}

export function twoCitations(version: number) {
  const book = paymentClaims();
  const older = book.tell(book.witness(2), 1);
  const other = book.tell(book.witness(3), 1, { version });
  book.tell(older, 0, { cue: "CITED", trust: 10000 });
  book.tell(other, 0, { cue: "CITED", version });
  return book.snapshot();
}

export function secret(version: number) {
  const book = paymentClaims();
  const report = book.tell(book.witness(1), 2, { version });
  book.tell(report, 0, { version, at: 101, cue: "CITED" });
  return book.snapshot();
}

export function citations(count: number) {
  const book = paymentClaims();
  for (let i = 0; i < count; i++) {
    const relay = book.tell(book.witness(i + 2), 1);
    book.tell(relay, 0, { cue: "CITED" });
  }
  return book.snapshot();
}

export function simultaneous(count: number, probe = first) {
  return Array.from({ length: count }, (_, i) => ({ ...probe, id: i }));
}
