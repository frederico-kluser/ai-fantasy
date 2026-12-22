/** Synthetic R10 relationship at the DIL-01 meeting, matching the first-person review of MEN-04. */
import { readFileSync } from "node:fs";
import {
  assessVillageRisk,
  consolidateArchiveFact,
  createVillageLedger,
  emptyVillageArchive,
  parseVillageLedgerFoundation,
  recordArchiveNews,
  recordVillageExchange,
  type ArchiveField,
  type VillageCreditContext,
  type VillageCreditProposal,
} from "@ai-fantasy/engine";
import { must, instantOf, residentOf, SQUARE } from "./village-encounter-fixtures.ts";
import { at, commitment, exchangeAt, foundation, key, loan } from "./village-exchange-cases.ts";
import { missionContext, POLICY } from "./village-risk-fixtures.ts";

const file = new URL("../../eval/village/economy/credit.json", import.meta.url);
const opening = must(parseVillageLedgerFoundation(JSON.parse(readFileSync(file, "utf8"))));
const creditor = { account: 0, resident: 0 };
const debtor = { account: 1, resident: 4 };
export const first = 6 * at;
export const second = 11 * at;
export const contract: VillageCreditProposal = {
  formatVersion: 1,
  creditor,
  debtor,
  task: 20,
  policy: { kind: "CASH" },
  guarantee: { resource: 1, quantity: 2, reserve: 91, release: 92 },
  installments: [
    { id: 1, due: first, amount: 20, charge: 3 },
    { id: 2, due: second, amount: 10, charge: 0 },
  ],
};

export function creditOpening(replay = false): VillageCreditContext {
  const terms = { ...loan, quantity: 30 };
  const decision = exchangeAt(true, commitment);
  const exchange = must(recordVillageExchange({ decision }, { ...key, terms, signed: true }));
  const risk = must(assessVillageRisk(missionContext(replay), POLICY));
  const ledger = must(createVillageLedger(foundation, opening));
  return {
    foundation,
    exchange,
    ledger,
    place: SQUARE,
    risk,
    archive: emptyVillageArchive(),
    mandates: [debtor, creditor],
  };
}

export function notice(code: number, recipient = 0, second = 86399) {
  const at = instantOf(second);
  const resident = residentOf(recipient);
  const records = [
    ["FLAG", 806],
    ["COUNT", 42],
    ["TERM", 4],
    ["VALUE", code],
  ] as const;
  const fields = records.map(([attribute, value]): ArchiveField => ({
    attribute,
    value,
    visibleAt: at,
    origin: "DIRECT_HISTORY",
    cause: null,
    subject: { kind: "SELF" },
    readers: [{ kind: "RESIDENT", resident }],
  }));
  const written = must(
    consolidateArchiveFact(emptyVillageArchive(), {
      kind: code === 5 ? "SPEECH" : code === 1 ? "PAYMENT" : "OCCURRENCE",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [resident],
      causes: [],
      fields,
    }),
  );
  return must(
    recordArchiveNews(written.archive, {
      source: { kind: "FACT", fact: written.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident, receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  ).archive;
}

export function signatures(seal: string, proposal: number | null = null, start = 1, t = at + 1) {
  return [
    { kind: "ASSENT", id: start, actor: 0, at: t, proposal, seal },
    { kind: "ASSENT", id: start + 1, actor: 4, at: t + 1, proposal, seal },
  ];
}
export function cutoff(seal: string) {
  return [
    ...signatures(seal),
    { kind: "FUND", id: 3, actor: 0, at: at + 3 },
    { kind: "CHARGE", id: 4, actor: 0, at: at + 4, installment: 1 },
    { kind: "PAY", id: 5, actor: 4, at: at + 5, installment: 1, amount: 13 },
    { kind: "COLLECT", id: 6, actor: 0, at: first + 1, installment: 1 },
    { kind: "ESTIMATE", id: 7, actor: 0, at: first + 2, amount: 8 },
  ];
}
