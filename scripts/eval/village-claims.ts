/** E1's private retraction only. Both arms share an immutable payment history. */
import { z } from "zod";

import {
  emptyVillageArchive,
  consolidateArchiveFact,
  recordArchiveNews,
  hashState,
  indexVillageClaims,
  parseVillageArchive,
  SECONDS_PER_DAY,
  type VillageArchive,
  type VillageClaimRecord,
  type VillageClaimIndex,
} from "@ai-fantasy/engine";

import { instantOf, must, residentOf } from "./village-encounter-fixtures.ts";

const DUE = 15 * SECONDS_PER_DAY - 1;
const B = 1;
const C = 2;
const PROPOSITION = 7;
const COPIES = 10;

// The envelope carries both v1 annotations. The engine checks every row
// and its link with the restored archive before the scenario can continue.
const checkpoint = z.strictObject({
  archive: z.unknown(),
  document: z.strictObject({ formatVersion: z.literal(1), claims: z.array(z.unknown()) }),
  impressions: z.strictObject({ formatVersion: z.literal(1), impressions: z.array(z.unknown()) }),
});

type Case = z.output<typeof checkpoint> & { readonly archive: VillageArchive };

function payment() {
  const readers = [0, B, C].map((id) => ({ kind: "RESIDENT" as const, resident: residentOf(id) }));
  const at = instantOf(DUE);
  const fact = must(
    consolidateArchiveFact(emptyVillageArchive(), {
      kind: "PAYMENT",
      occurredAt: at,
      consolidatedAt: at,
      author: { kind: "AUTHORITY", authority: "ENGINE" },
      participants: [residentOf(0)],
      causes: [],
      fields: [
        {
          attribute: "AMOUNT",
          value: 7,
          subject: { kind: "SELF" },
          origin: "DIRECT_HISTORY",
          cause: null,
          readers,
          visibleAt: at,
        },
      ],
    }),
  );
  const first = must(
    recordArchiveNews(fact.archive, {
      source: { kind: "FACT", fact: fact.fact.id, perspective: "DIRECT", perceivedAt: at },
      receipt: { resident: residentOf(0), receivedAt: at },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  );
  return first.archive;
}

function deliver(state: Case, resident: number, target: number | null): Case {
  const witness = state.archive.news[0];
  if (witness === undefined) throw new Error("missing payment witness");
  const withdrawal = target !== null;
  const receivedAt = instantOf(withdrawal ? DUE + 1 : DUE);
  const added = must(
    recordArchiveNews(state.archive, {
      source: { kind: "NEWS", news: witness.id },
      receipt: { resident: residentOf(resident), receivedAt },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
    }),
  );
  const claim: VillageClaimRecord = {
    news: added.news.id,
    resident,
    proposition: PROPOSITION,
    action: withdrawal ? "RETRACT" : "REPORT",
    target,
    cue: "SPEAKER",
    trust: 0,
    diagnosis: "RUMOR",
  };
  const impression = { news: claim.news, resident, reportedBy: 0, importance: 0 };
  return {
    archive: added.archive,
    document: { formatVersion: 1, claims: [...state.document.claims, claim] },
    impressions: { formatVersion: 1, impressions: [...state.impressions.impressions, impression] },
  };
}

function dayFifteen(): Case {
  let state: Case = {
    archive: payment(),
    document: { formatVersion: 1, claims: [] },
    impressions: { formatVersion: 1, impressions: [] },
  };
  for (let i = 0; i < COPIES; i++) state = deliver(state, B, null);
  return deliver(state, C, null);
}

function indexOf(state: Case): VillageClaimIndex {
  return must(indexVillageClaims(state.archive, state.document, state.impressions));
}

function reopen(serialized: string): Case {
  const saved = checkpoint.parse(JSON.parse(serialized));
  return { ...saved, archive: must(parseVillageArchive(saved.archive)) };
}

function withdraw(prefix: Case) {
  const before = indexOf(prefix);
  const reports = before.diagnostics.filter(
    ({ news }) => prefix.archive.news[news]?.receipt.resident === B,
  );
  const target = reports[0]?.news;
  if (target === undefined) throw new Error("missing initial E1 statement");
  return { before, target, copies: reports.length, delivered: deliver(prefix, B, target) };
}

function read(index: VillageClaimIndex, resident: number, at: number) {
  return must(index.read({ resident, proposition: PROPOSITION, at }));
}

function siblings(index: VillageClaimIndex) {
  return { b: read(index, B, DUE + 1), c: read(index, C, DUE + 1) };
}

function verdicts(pair: ReturnType<typeof siblings>) {
  return { b: pair.b.acceptedVersion, c: pair.c.acceptedVersion };
}

/** Reopen day fifteen before delivering the withdrawal to sibling B alone. */
export function observeVillageClaims() {
  const prefix = dayFifteen();
  const { before, copies, delivered } = withdraw(prefix);
  const original = read(before, B, DUE);
  const control = siblings(before);
  const variant = siblings(indexOf(delivered));
  const restored = reopen(JSON.stringify(prefix));
  const replay = withdraw(restored);
  const resumed = siblings(indexOf(replay.delivered));
  return {
    copies,
    restoredTarget: replay.target,
    savedPrefix: hashState(prefix),
    restoredPrefix: hashState(restored),
    roots: new Set(before.diagnostics.map(({ root }) => root)).size,
    supportBefore: original.alternatives[0]?.support ?? 0,
    originalVersion: original.acceptedVersion,
    withoutDelivery: verdicts(control),
    withDelivery: verdicts(variant),
    sameOccurrence: hashState(prefix.archive.facts) === hashState(delivered.archive.facts),
    sameUninformedSibling: hashState(control.c) === hashState(variant.c),
    before: hashState(control),
    continuous: hashState(variant),
    reopened: hashState(resumed),
  };
}

if (import.meta.main) console.log(JSON.stringify(observeVillageClaims(), null, 2));
