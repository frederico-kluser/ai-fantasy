/** VID-06: a debtor who owns a home, cares for a child and has an unpaid shift. */
import { createVillageLedger } from "../../src/village/ledger.ts";
import { createVillageFamily, recordFamilyEvents } from "../../src/village/family.ts";
import { emptyVillageArchive } from "../../src/village/archive.ts";
import { value, instant } from "./village.ts";
import { residentId, factId } from "./village-foundation.ts";
import { baseHousing } from "./village-housing.ts";
import {
  accountId,
  ledgerOpening,
  loanOrder,
  runLedgerOk,
  householdHolder,
} from "./village-ledgers.ts";
import { needsContext, START } from "./village-needs.ts";

export const END = START + 7200;
export const WAGE = {
  eventId: 700,
  at: 86400,
  order: { kind: "TRANSFER", operationId: 22, from: 1, to: 0, resource: 0, amount: 9 },
};
export const ACCIDENT = { fact: 710, at: END, cause: "ACCIDENT" };
export const DISASTER = { fact: 711, at: END, cause: "DISASTER" };
export const message = { source: 1, recipient: 3, at: END + 120 };
export const example = {
  formatVersion: 1,
  resident: 0,
  key: { low: 11, high: 23 },
  fact: 720,
  episodes: [],
  shocks: [ACCIDENT],
  witnesses: [1],
  messages: [message],
  activities: [
    { eventId: 700, from: START, until: END - 1800, kind: "WORK" },
    { eventId: 701, from: END - 1800, until: END + 900, kind: "WORK" },
    { eventId: 702, from: END, until: END + 3600, kind: "OFFER" },
  ],
  payments: [WAGE],
};

export function mortalityContext(step = 8) {
  const { foundation, life } = needsContext(step);
  const initial = value(createVillageFamily(life, { key: example.key, ancestry: [] }));
  const family = value(
    recordFamilyEvents(life, initial, [
      {
        kind: "CARE",
        fact: factId(717),
        source: residentId(0),
        target: residentId(2),
        at: instant(START),
      },
    ]),
  );
  const opening = value(
    createVillageLedger(foundation, {
      ...ledgerOpening(),
      accounts: [
        { account: accountId(0), holder: { kind: "RESIDENT", resident: residentId(0) } },
        { account: accountId(1), holder: householdHolder(1) },
      ],
    }),
  );
  const ledger = runLedgerOk(opening, 1, [loanOrder(21, 1, 0, 7)]).ledger;
  return {
    foundation,
    life,
    family,
    housing: baseHousing(foundation),
    ledger,
    archive: emptyVillageArchive(),
  };
}
