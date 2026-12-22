/** Cross-check the command, legacy event and private copies before assigning any details. */
import { ACT_IDS } from "../presets/acts.ts";
import type { ToneId } from "../presets/tones.ts";
import type { ActResolved } from "../scene/events.ts";
import { gridOf, nowAt } from "../scene/view.ts";
import { canonicalize } from "../session/canonical.ts";
import { canSee } from "../space/sight.ts";
import type { ArchiveFact, ArchiveNews } from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import { encounterResidentOf } from "./encounter-projection.ts";
import type {
  EncounterDecided,
  EncounterDecisionResult,
  EncounterState,
} from "./encounter-types.ts";
import type { ExchangeInterpretation, ExchangeReceipt } from "./exchange-schema.ts";
import type { ResidentId } from "./ids.ts";

interface Reading {
  readonly resident: ResidentId;
  readonly at: Instant;
  readonly source: ExchangeReceipt["source"];
  readonly perspective: ExchangeReceipt["perspective"];
  readonly tone: ToneId | null;
  readonly sawSignature: boolean;
}

function matchesAct(cmd: EncounterDecided, event: ActResolved, fact: ArchiveFact) {
  if (cmd.kind !== "ACT" || cmd.author !== event.author || cmd.fact !== event.fact) return false;
  if (event.tick !== cmd.tick || event.ticks !== cmd.ticks) return false;
  if (fact.author.kind !== "RESIDENT" || fact.author.resident !== cmd.resident) return false;
  const term = fact.fields.find((field) => field.attribute === "TERM");
  return (
    term?.value === ACT_IDS.indexOf(event.label.act) &&
    canonicalize(cmd.label) === canonicalize(event.label)
  );
}

function heard(state: EncounterState, cmd: EncounterDecided, act: ActResolved) {
  if (encounterResidentOf(state.projection, act.author) !== cmd.resident) return false;
  const mapped = act.listeners.map((row) => ({
    character: row.id,
    resident: encounterResidentOf(state.projection, row.id),
    perspective: row.perspective,
  }));
  return canonicalize(mapped) === canonicalize(cmd.listeners);
}

function sees(state: EncounterState, event: ActResolved, news: ArchiveNews) {
  const { projection, scene } = state;
  const reader = news.receipt.resident;
  const listener = scene.characters.find(
    (row) => encounterResidentOf(projection, row.id) === reader,
  );
  const author = scene.characters.find((row) => row.id === event.author);
  if (!author || !listener) return false;
  return canSee(gridOf(scene), listener.cell, author.cell, nowAt(scene, event.tick).vision);
}

function toneFor(state: EncounterState, event: ActResolved, news: ArchiveNews) {
  const { observer, perspective } = news.perception;
  if (encounterResidentOf(state.projection, event.author) === observer) {
    return perspective === "DIRECT" ? event.label.tone : undefined;
  }
  const row = event.listeners.find(
    (item) => encounterResidentOf(state.projection, item.id) === observer,
  );
  if (row?.perspective !== perspective) return undefined;
  return perspective === "DIRECT" ? row.tone : null;
}

function delivered(state: EncounterState, act: ActResolved, fact: ArchiveFact, signed: boolean) {
  const copies = state.archive.news.filter(
    (row) => row.occurrence === fact.id && row.lineage.parent === null,
  );
  if (copies.length !== act.listeners.length + 1) return null;
  const recipients = new Set<ResidentId>();
  const records: Reading[] = [];
  for (const copy of copies) {
    const { resident, receivedAt: at } = copy.receipt;
    const tone = toneFor(state, act, copy);
    if (tone === undefined || recipients.has(resident) || at !== fact.occurredAt) return null;
    if (copy.perception.observer !== resident || copy.perception.perceivedAt !== at) return null;
    recipients.add(resident);
    const perspective = copy.perception.perspective;
    if (perspective === "TOLD") return null;
    records.push({
      resident,
      at,
      perspective,
      tone,
      source: copy.id,
      sawSignature: signed && sees(state, act, copy),
    });
  }
  return records;
}

function silence(
  decision: EncounterDecisionResult,
  cmd: EncounterDecided,
  fact: ArchiveFact,
): Reading[] | null {
  const paused = decision.events.find((row) => row.kind === "Silence");
  if (!paused || paused.tick !== cmd.tick || fact.kind !== "OBSERVATION") return null;
  if (cmd.author !== null || cmd.resident !== null || cmd.label !== null) return null;
  if (
    canonicalize(fact.participants) !== canonicalize(decision.encounter.projection.groups.attention)
  )
    return null;
  return fact.participants.map((resident) => ({
    resident,
    at: fact.consolidatedAt,
    source: null,
    perspective: "SILENCE",
    tone: null,
    sawSignature: false,
  }));
}

function sources(decision: EncounterDecisionResult, cmd: EncounterDecided, signed: boolean) {
  const { encounter: state, events } = decision;
  const fact = state.archive.facts[cmd.archiveFact];
  if (!fact || fact.occurredAt !== cmd.at) return null;
  if (cmd.kind === "SILENCE") return silence(decision, cmd, fact);
  const act = events.find((row) => row.kind === "ActResolved");
  if (!act || !matchesAct(cmd, act, fact) || !heard(state, cmd, act)) return null;
  return delivered(state, act, fact, signed);
}

/** Stable ids are local to a single meeting and archive fact, independent of receipt order. */
export function readings(
  decision: EncounterDecisionResult,
  cmd: EncounterDecided,
  signed: boolean,
) {
  const sourcesAtEmission = sources(decision, cmd, signed);
  if (!sourcesAtEmission) return null;
  const receipts: ExchangeReceipt[] = [];
  const interpretations: ExchangeInterpretation[] = [];
  for (const row of sourcesAtEmission.sort((a, b) => a.resident - b.resident)) {
    const id = 5 + 2 * receipts.length;
    const { resident, at, source, perspective, tone, sawSignature } = row;
    const complete = perspective === "DIRECT" || perspective === "SILENCE";
    receipts.push({ id, emission: 4, resident, source, at, perspective });
    interpretations.push({
      id: id + 1,
      receipt: id,
      content: complete ? 2 : null,
      tone,
      signature: sawSignature ? true : null,
    });
  }
  return { receipts, interpretations };
}
