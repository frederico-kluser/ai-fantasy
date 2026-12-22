/** Synthetic private histories for PSI-01. The loan references the same fact in both stores. */
import { emptyVillageArchive, type VillageArchive } from "../../src/village/archive.ts";
import { SECONDS_PER_DAY } from "../../src/village/calendar.ts";
import {
  ARCHIVIST,
  factInput,
  factNewsSource,
  field,
  newsInput,
  newsSource,
  recordFactOk,
  recordNewsOk,
  residentId,
  residentReader,
} from "./village-archive.ts";
import { baseLedger, loanOrder, paymentOrder, runLedgerOk } from "./village-ledgers.ts";

export function childhoodArchive(): VillageArchive {
  let archive = emptyVillageArchive();
  for (let second = 0; second <= 50; second++) {
    const at = 100 + second;
    const { archive: next, fact } = recordFactOk(
      archive,
      factInput({
        kind: second === 0 ? "BIRTH" : "OCCURRENCE",
        occurredAt: at,
        fields: [
          field({
            attribute: "COUNT",
            value: second + 1,
            readers: [residentReader(1)],
            visibleAt: at,
          }),
        ],
      }),
    );
    const source = factNewsSource(fact.id, "DIRECT", at);
    archive = recordNewsOk(next, newsInput({ source, recipient: 1, receivedAt: at })).archive;
  }
  return archive;
}

export function loanHistory() {
  const readers = [ARCHIVIST, residentReader(0), residentReader(1)];
  // Keep the archive id distinct from the obligation id assigned by the ledger.
  const prior = recordFactOk(
    emptyVillageArchive(),
    factInput({
      occurredAt: 0,
      fields: [field({ attribute: "FLAG", visibleAt: 0 })],
    }),
  );
  const loan = recordFactOk(
    prior.archive,
    factInput({
      author: { kind: "RESIDENT", resident: residentId(1) },
      fields: [field({ attribute: "AMOUNT", value: 130, readers })],
    }),
  );
  const order = { ...loanOrder(1, 1, 0, 130), fact: loan.fact.id };
  const granted = runLedgerOk(baseLedger(), 100, [order]).ledger;
  const ledger = runLedgerOk(granted, 100 + SECONDS_PER_DAY, [paymentOrder(2, 0, 60)]).ledger;
  const source = factNewsSource(loan.fact.id);
  const debtor = recordNewsOk(loan.archive, newsInput({ source, recipient: 0, receivedAt: 100 }));
  const creditor = recordNewsOk(
    debtor.archive,
    newsInput({ source, recipient: 1, receivedAt: 100, version: 8 }),
  );
  return { archive: creditor.archive, ledger, loan: loan.fact.id };
}

export function forwardedFragment(): VillageArchive {
  const readers = [residentReader(1), residentReader(2), residentReader(3)];
  const occurred = recordFactOk(
    emptyVillageArchive(),
    factInput({
      fields: [
        field({ attribute: "COUNT", value: 2, readers }),
        field({ attribute: "TERM", value: 99, readers }),
      ],
    }),
  );
  const source = factNewsSource(occurred.fact.id, "FRAGMENT");
  const heard = recordNewsOk(
    occurred.archive,
    newsInput({ source, recipient: 1, receivedAt: 100 }),
  );
  const relay = newsSource(heard.news.id);
  const early = recordNewsOk(
    heard.archive,
    newsInput({ source: relay, recipient: 2, receivedAt: 100 }),
  );
  return recordNewsOk(
    early.archive,
    newsInput({ source: relay, recipient: 3, receivedAt: 100 + SECONDS_PER_DAY }),
  ).archive;
}
