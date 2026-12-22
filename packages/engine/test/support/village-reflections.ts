/** Immutable report chains and actual personal activities for PSI-08. */
import { indexVillageClaims } from "../../src/village/claims.ts";
import { advanceVillageEmotions, createVillageEmotions } from "../../src/village/emotions.ts";
import { startVillageActivity, type VillageNeedsState } from "../../src/village/needs.ts";
import { paymentClaims } from "./village-claims.ts";
import { shock } from "./village-emotions.ts";
import { START, needsState } from "./village-needs.ts";
import { value } from "./village.ts";

export const DAY = 86400;
export const FINAL = 5 * DAY - 1;
export const TOPIC = { proposition: 7, motive: "RUMOR", salience: 10000, pending: true };
export const CHOOSE = { kind: "CHOOSE", proposition: 7, at: START };
export const PROFILE = {
  formatVersion: 1,
  style: "RUMINATIVE",
  key: { low: 17, high: 23 },
  topics: [TOPIC],
  changes: [],
};

type Variant = "PLAIN" | "ECHO" | "CORRECT" | "RETRACT" | "OTHER" | "PAIR" | "RENEW";

/** Evidence is created by the archive, never by a return to the same thought. */
export function reports(variant: Variant = "PLAIN") {
  const book = paymentClaims();
  const source = book.witness(1);
  const first = book.tell(source, variant === "OTHER" ? 2 : 0, { at: START });
  const at = START + 660;
  if (variant === "PAIR") book.tell(source, 0, { at: START, proposition: 8 });
  if (variant === "ECHO") book.tell(source, 0, { at });
  if (variant === "RENEW") {
    book.tell(source, 0, { at, action: "RETRACT", target: first });
    book.tell(book.witness(2), 0, { at: at + 200, version: 2 });
  }
  if (variant === "CORRECT" || variant === "RETRACT") {
    book.tell(source, 0, {
      at,
      action: variant,
      target: first,
      version: variant === "CORRECT" ? 2 : 1,
    });
  }
  const { archive, document, impressions } = book.snapshot();
  const rows = impressions.impressions.map((row) => ({ ...row, importance: 10000 }));
  const index = value(
    indexVillageClaims(archive, document, { formatVersion: 1, impressions: rows }),
  );
  return { index, archive };
}

export function waiting(until = FINAL) {
  const saturated = needsState({ fatigue: 9000, hunger: 9000, thirst: 9000, hygiene: 9000 });
  return value(startVillageActivity(saturated, { activity: "WAIT", until }));
}

export function mind(
  body: VillageNeedsState = waiting(),
  variant: Variant = "PLAIN",
  stressed = false,
) {
  const emotions = value(createVillageEmotions(body, { formatVersion: 1, baselines: {} }));
  const current = stressed
    ? value(advanceVillageEmotions(emotions, body, shock("REMORSE")))
    : emotions;
  return { body, emotions: current, claims: reports(variant).index };
}

export function repeatedChoice() {
  return { ...PROFILE, changes: [CHOOSE, { ...CHOOSE, at: START + 660 }] };
}

export function inquiry(at: number, resident = 0) {
  return { at, resident, proposition: 7 };
}
