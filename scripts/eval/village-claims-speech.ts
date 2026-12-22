import {
  indexVillageClaims,
  type VillageArchive,
  type VillageClaimRecord,
} from "@ai-fantasy/engine";

import { loadFoundation, must } from "./village-encounter-fixtures.ts";
import { runMonth } from "./village-first-month.ts";
import { monthSpeechArchive } from "./village-month-encounter.ts";

// One private question about the denial at this meeting, independent of the payment echoes.
const DENIAL = 2025;
const HEARER = 1;

function annotate(heard: VillageArchive["news"]): VillageClaimRecord[] {
  const first = heard[0];
  if (!first) throw new Error("Missing initial E1 speech receipt");
  return heard.map(({ id, receipt }) => ({
    news: id,
    resident: receipt.resident,
    proposition: DENIAL,
    action: id === first.id ? "REPORT" : "RETRACT",
    target: id === first.id ? null : first.id,
    cue: "UNKNOWN",
    trust: 0,
    // Hearing a speech act is only hearsay about the fight. Neither act discloses ground truth.
    diagnosis: "RUMOR",
  }));
}

function receipts(archive: VillageArchive) {
  return archive.news.map(({ id, occurrence, receipt, perception }) => ({
    id,
    occurrence,
    resident: receipt.resident,
    at: receipt.receivedAt,
    perspective: perception.perspective,
  }));
}

/** Reopen E1 and index only the private reports of its listener, never the fight itself. */
export function reviewMonthSpeech(delivered: boolean) {
  const { prefix, proof } = runMonth({ delivered, restore: true });
  const scene = proof.encounter;
  if (!scene) throw new Error("Missing restored E1 conversation");
  const archive = monthSpeechArchive(loadFoundation(), proof.visits, delivered);
  const heard = archive.news.filter((row) => row.receipt.resident === HEARER);
  const claims = annotate(heard);
  const index = must(indexVillageClaims(archive, { formatVersion: 1, claims }));
  const read = (resident: number, at: number) =>
    must(index.read({ resident, proposition: DENIAL, at }));
  const others = proof.receivers.flatMap((row) => row.residents).filter((id) => id !== HEARER);
  return {
    prefix,
    scene,
    receipts: receipts(archive),
    heard,
    claims,
    archive,
    receivers: proof.receivers,
    before: read(HEARER, scene.interventionAt - 1),
    atCut: read(HEARER, scene.interventionAt),
    noSupport: others
      .map((id) => read(id, scene.interventionAt))
      .filter((row) => row.reason === "NO_EVIDENCE" && row.alternatives.length === 0)
      .map((row) => row.resident),
  };
}
