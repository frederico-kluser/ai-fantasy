import { describe, expect, it } from "vitest";

import { hashState } from "../session/hash.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { indexVillageEpisodes, villageEpisodeAt } from "./episodes.ts";
import { balanceOf, obligationLedger } from "./ledger.ts";
import { instant, value } from "../../test/support/village.ts";
import {
  ARCHIVIST,
  circularArchiveRaw,
  residentReader,
  saleArchive,
  tenEchoArchive,
} from "../../test/support/village-archive.ts";
import {
  childhoodArchive,
  forwardedFragment,
  loanHistory,
} from "../../test/support/village-episodes.ts";
import { accountId, obligationId, resourceId } from "../../test/support/village-ledgers.ts";

const DAY = SECONDS_PER_DAY;
const namedSource = { news: 1, resident: 2, importance: 0, reportedBy: 1 };

describe("private village episodes (PSI-01)", () => {
  it("given 51 distinct receipts when reopening a childhood episode twenty years later then it retains its own detail", () => {
    const archive = childhoodArchive();
    const impressions = [{ news: 0, resident: 1, importance: 10000, reportedBy: null }];
    const index = value(indexVillageEpisodes(archive, { formatVersion: 1, impressions }));
    const observer = residentReader(1);
    const before = value(index.read({ observer, at: instant(150) }));
    const after = value(index.read({ observer, at: instant(100 + 7300 * DAY) }));
    const reopened = value(
      indexVillageEpisodes(JSON.parse(JSON.stringify(archive)), { formatVersion: 1, impressions }),
    );

    expect(before.entries).toHaveLength(51);
    expect(villageEpisodeAt(after, 1)).toMatchObject({
      receivedAt: 100,
      importance: 10000,
      fidelity: 3333,
      details: [{ attribute: "COUNT", value: 1 }],
    });
    expect(value(reopened.read({ observer, at: instant(150) }))).toEqual(before);
  });

  it("given a loan with partial payment when the debtor forgets then the archive, obligation, credit and balance remain intact", () => {
    const { archive, ledger, loan } = loanHistory();
    const before = hashState(archive);
    const impressions = [{ news: 1, resident: 1, importance: 10000, reportedBy: null }];
    const index = value(indexVillageEpisodes(archive, { formatVersion: 1, impressions }));
    const observer = residentReader(0);
    const weak = value(index.read({ observer, at: instant(100 + 3 * DAY) }));
    const intact = value(index.read({ observer: residentReader(1), at: instant(100 + 3 * DAY) }));
    const at = instant(100 + 10000 * DAY);
    const forgotten = value(index.read({ observer, at }));
    const creditor = value(index.read({ observer: residentReader(1), at }));

    expect(weak.entries).toMatchObject([{ fidelity: 2500, version: null, details: [] }]);
    expect(intact.entries).toMatchObject([
      { version: 8, details: [{ attribute: "AMOUNT", value: 130 }] },
    ]);
    expect(villageEpisodeAt(weak, loan)).toMatchObject({ details: [] });
    expect(forgotten.entries).toEqual([]);
    expect(villageEpisodeAt(forgotten, 1)).toBeNull();
    expect(creditor.entries).toMatchObject([{ version: null, details: [] }]);
    expect(hashState(archive)).toBe(before);
    expect(obligationLedger(ledger, obligationId(0))).toMatchObject({
      debt: 70,
      right: 70,
      obligation: { id: 0, deadline: { id: loan } },
    });
    expect(balanceOf(ledger, accountId(0), resourceId(0))).toBe(90);
  });

  it("given a named relay and nine other copies when its precision fades then only the hearer's anonymous impression remains", () => {
    const { archive } = tenEchoArchive();
    const index = value(
      indexVillageEpisodes(archive, { formatVersion: 1, impressions: [namedSource] }),
    );
    const observer = residentReader(2);
    const early = value(index.read({ observer, at: instant(101) }));
    const anonymous = value(indexVillageEpisodes(archive));
    const withoutName = value(anonymous.read({ observer, at: instant(101) }));
    const weak = value(index.read({ observer, at: instant(101 + 2 * DAY) }));

    expect(value(index.read({ observer, at: instant(100) })).entries).toEqual([]);
    expect(withoutName.entries).toMatchObject([{ reportedBy: null }]);
    expect(early.entries).toEqual([
      {
        kind: "MEMORY",
        alias: 1,
        receivedAt: 101,
        perspective: "TOLD",
        importance: 0,
        fidelity: 7999,
        acceptance: "UNASSESSED",
        reportedBy: 1,
        version: 1,
        details: [{ attribute: "AMOUNT", value: 7 }],
      },
    ]);
    expect(weak.entries).toEqual([
      {
        kind: "MEMORY",
        alias: 1,
        receivedAt: 101,
        perspective: "TOLD",
        importance: 0,
        fidelity: 2666,
        acceptance: "UNASSESSED",
        reportedBy: null,
        version: null,
        details: [],
      },
    ]);
    expect(villageEpisodeAt(weak, 0)).toBeNull();
    expect(villageEpisodeAt(weak, Number.MAX_VALUE)).toBeNull();
    expect(villageEpisodeAt(weak, 2)).toBeNull();
    expect(villageEpisodeAt(weak, 9)).toBeNull();
    expect(villageEpisodeAt(weak, 1)).toEqual(weak.entries[0]);
  });

  it("given field access without a receipt when the author reads then no occurrence is remembered", () => {
    const index = value(indexVillageEpisodes(saleArchive().archive));
    const history = value(index.read({ observer: residentReader(11), at: instant(200) }));

    expect(history.entries).toEqual([]);
    expect(villageEpisodeAt(history, 1)).toBeNull();
  });

  it("given a sale with a delayed term when an archivist reads then only visible authorized fields of the fact are shown", () => {
    const index = value(indexVillageEpisodes(tenEchoArchive().archive));
    const before = value(index.read({ observer: ARCHIVIST, at: instant(99) }));
    const sale = value(index.read({ observer: ARCHIVIST, at: instant(199) }));
    const hidden = value(indexVillageEpisodes(forwardedFragment())).read({
      observer: ARCHIVIST,
      at: instant(200),
    });

    expect(before.entries).toEqual([]);
    expect(sale.entries).toEqual([
      {
        kind: "FACT",
        alias: 1,
        occurrence: "SALE",
        occurredAt: 100,
        details: [{ attribute: "AMOUNT", value: 7, origin: "DIRECT_HISTORY" }],
      },
    ]);
    expect(value(hidden).entries).toEqual([]);
  });

  it("given a fragment when it is relayed twice at different ages then neither recipient recovers the missing term", () => {
    const index = value(indexVillageEpisodes(forwardedFragment()));
    const early = value(index.read({ observer: residentReader(2), at: instant(100) }));
    const late = value(index.read({ observer: residentReader(3), at: instant(100 + DAY) }));

    expect(early.entries).toMatchObject([
      { perspective: "TOLD", fidelity: 4000, details: [{ attribute: "COUNT", value: 2 }] },
    ]);
    expect(late.entries).toMatchObject([
      { perspective: "TOLD", fidelity: 2000, version: null, details: [] },
    ]);
  });

  it("given a copy when reading in two twelve-hour intervals then precision equals a single full-day read", () => {
    const archive = tenEchoArchive().archive;
    const index = value(indexVillageEpisodes(archive));
    const fresh = value(indexVillageEpisodes(archive));
    const observer = residentReader(1);
    const cut = { observer, at: instant(100 + DAY) };

    expect(value(index.read({ observer, at: instant(100 + 43200) })).entries).toMatchObject([
      { fidelity: 6666 },
    ]);
    expect(value(index.read(cut)).entries).toMatchObject([{ fidelity: 5000 }]);
    expect(index.read(cut)).toEqual(fresh.read(cut));
    expect(value(index.read({ observer, at: instant(Number.MAX_SAFE_INTEGER) })).entries).toEqual(
      [],
    );
  });

  it("given a corrupt history when indexing then no partially validated record is available", () => {
    expect(indexVillageEpisodes(circularArchiveRaw())).toEqual({
      ok: false,
      error: { code: "INVALID_ARCHIVE" },
    });
  });

  it.each([
    { formatVersion: 2, impressions: [] },
    { formatVersion: 1, impressions: [namedSource, namedSource] },
    { formatVersion: 1, impressions: [{ ...namedSource, reportedBy: 11 }] },
    { formatVersion: 1, impressions: [{ ...namedSource, resident: 3 }] },
    { formatVersion: 1, impressions: [{ ...namedSource, news: 200 }] },
    { formatVersion: 1, impressions: [{ ...namedSource, importance: 10001 }] },
  ])(
    "given impossible or ambiguous impressions when indexing then the document is rejected (#%#)",
    (document) => {
      expect(indexVillageEpisodes(tenEchoArchive().archive, document)).toEqual({
        ok: false,
        error: { code: "INVALID_IMPRESSIONS" },
      });
    },
  );

  it("given an invalid observer or cut when reading then neither grants access", () => {
    const index = value(indexVillageEpisodes(tenEchoArchive().archive));
    const invalid = { ok: false, error: { code: "INVALID_READ" } };

    expect(index.read({ observer: { kind: "RESIDENT", resident: -1 }, at: 200 })).toEqual(invalid);
    expect(index.read({ observer: { kind: "ARCHIVIST", resident: 11 }, at: 200 })).toEqual(invalid);
    expect(index.read({ observer: ARCHIVIST, at: -1 })).toEqual(invalid);
  });
});
