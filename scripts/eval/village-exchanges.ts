/** Reopen the original speech and supplement without rendering it or advancing the conversation. */
import { isDeepStrictEqual } from "node:util";
import {
  createVillageLedger,
  hashState,
  parseVillageArchive,
  projectVillageArchive,
  proveVillageLoan,
  readVillageExchange,
  recordVillageExchange,
  type EncounterDecisionResult,
  type VillageExchange,
} from "@ai-fantasy/engine";
import { instantOf, must, residentOf } from "./village-encounter-fixtures.ts";
import {
  at,
  commitment,
  exchangeAt,
  foundation,
  ignoredCharge,
  key,
  loan,
  pause,
  report,
  settle,
  supplement,
} from "./village-exchange-cases.ts";
import { loadOpening } from "./village-ledgers.ts";

function heard(exchange: VillageExchange, resident: number) {
  return must(readVillageExchange(exchange, { resident, at: at + 20 }));
}

function reopen(decision: EncounterDecisionResult) {
  const archive = must(parseVillageArchive(JSON.parse(JSON.stringify(decision.encounter.archive))));
  const context = { decision: { ...decision, encounter: { ...decision.encounter, archive } } };
  return must(recordVillageExchange(context, JSON.parse(JSON.stringify(supplement))));
}

function mask({ encounter }: EncounterDecisionResult) {
  const { archive } = encounter;
  const observer = { kind: "RESIDENT" as const, resident: residentOf(5) };
  const view = must(projectVillageArchive(archive, { observer, at: instantOf(at) }));
  const receipt = archive.news.find((row) => row.receipt.resident === 5);
  return {
    hash: hashState(archive),
    before: receipt?.claims.map((row) => row.attribute) ?? [],
    fields: view.facts[0]?.fields.map((row) => row.attribute) ?? [],
    claims: view.news[0]?.claims.map((row) => row.attribute) ?? [],
  };
}

function otherAmount(decision: EncounterDecisionResult, exchange: VillageExchange) {
  const original = exchange.content.value.terms;
  if (!original) throw new Error("Missing loan terms");
  const changed = {
    ...key,
    signed: exchange.emission.signed,
    intention: exchange.intention.value,
    omission: exchange.omission.value,
    terms: { ...original, quantity: 900 },
  };
  return must(recordVillageExchange({ decision }, changed));
}

function interpretations(decision: EncounterDecisionResult) {
  const exchange = must(recordVillageExchange({ decision }, supplement));
  const other = otherAmount(decision, exchange);
  const seen = exchangeAt(false);
  const witnessed = must(recordVillageExchange({ decision: seen }, supplement));
  const sender = heard(exchange, 0);
  const recipient = heard(exchange, 4);
  const partial = heard(exchange, 5);
  const witness = heard(witnessed, 5);
  const restored = reopen(decision);
  const interrupted = pause(decision);
  const checks = [
    { name: "reopen", same: isDeepStrictEqual(exchange, restored) },
    { name: "parties", same: isDeepStrictEqual(sender?.content, recipient?.content) },
    { name: "privacy", same: isDeepStrictEqual(partial, heard(other, 5)) },
    { name: "absent", same: heard(exchange, 2) === null },
    {
      name: "emission",
      same:
        hashState(interrupted.encounter.archive.facts[0]) ===
        hashState(decision.encounter.archive.facts[0]),
    },
  ];
  const first = checks.find((row) => !row.same);
  return {
    exchange,
    partial,
    witness,
    interruption: interrupted.outcome,
    direct: recipient?.content?.terms ?? null,
    divergence: first ? { at, until: at + 7, check: first.name } : null,
    fragmentMask: mask(decision),
    witnessMask: mask(seen),
    final: hashState(exchange),
    reopened: hashState(restored),
  };
}

function alternatives() {
  const offered = must(
    recordVillageExchange({ decision: exchangeAt(true, commitment) }, { ...key, terms: loan }),
  );
  const terms = { kind: "PAYMENT", resource: 0, quantity: 100 };
  const alleged = must(
    recordVillageExchange({ decision: exchangeAt(true, report) }, { ...key, terms }),
  );
  const quiet = ignoredCharge();
  return {
    promise: heard(offered, 4)?.content?.kind ?? null,
    report: heard(alleged, 4)?.content?.kind ?? null,
    charge: heard(quiet, 4)?.content?.kind ?? null,
  };
}

export function observeVillageExchanges() {
  const initial = createVillageLedger(foundation, loadOpening());
  const ledger = must(initial);
  const before = hashState(ledger);
  const decision = exchangeAt();
  const opening = hashState(decision);
  const { exchange, ...views } = interpretations(decision);
  const examples = alternatives();
  const afterSpeech = hashState(ledger);
  const closed = settle(ledger);
  const proof = must(
    proveVillageLoan({ foundation, exchange, ledger: closed }, { operationId: 22, at: at + 20 }),
  );
  return {
    opening,
    unchanged: hashState(decision) === opening,
    ...views,
    ...examples,
    before,
    afterSpeech,
    afterTransfer: hashState(closed),
    proof,
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillageExchanges(), null, 2));
