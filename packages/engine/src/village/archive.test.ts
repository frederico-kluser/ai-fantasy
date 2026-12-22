import { describe, expect, it } from "vitest";

import {
  ARCHIVE_FORMAT_VERSION,
  ARCHIVE_PROJECTION_VERSION,
  emptyVillageArchive,
} from "./archive.ts";
import { archiveProjectionSchema, parseVillageArchive } from "./archive-schema.ts";
import { instant } from "../../test/support/village.ts";
import {
  ARCHIVIST,
  archiveInstant,
  circularArchiveRaw,
  factInput,
  factNewsSource,
  field,
  newsInput,
  newsSource,
  projectOk,
  recordDiagnosticOk,
  recordFactError,
  recordFactOk,
  recordNewsError,
  recordNewsOk,
  residentId,
  residentReader,
  saleArchive,
  tenEchoArchive,
} from "../../test/support/village-archive.ts";

describe("village archive (ARQ-01)", () => {
  it("given a fact with no witness when consolidating then it stays in the archive and only an authorized reader projects it", () => {
    const witnessless = recordFactOk(
      emptyVillageArchive(),
      factInput({
        kind: "SALE",
        fields: [field({ attribute: "AMOUNT", value: 7, readers: [ARCHIVIST], visibleAt: 100 })],
      }),
    );

    expect(witnessless.archive.news).toEqual([]);
    expect(witnessless.archive.facts).toHaveLength(1);
    expect(projectOk(witnessless.archive, residentReader(1), 150).facts).toEqual([]);
    const projected = projectOk(witnessless.archive, ARCHIVIST, 150);
    expect(projected.facts).toHaveLength(1);
    expect(projected.facts[0]).toMatchObject({ alias: 1, kind: "SALE", occurredAt: instant(100) });
    expect(projected.facts[0]?.fields).toEqual([
      {
        attribute: "AMOUNT",
        value: 7,
        origin: "DIRECT_HISTORY",
        subject: { kind: "EVENT", alias: 1 },
        cause: null,
        visibleAt: instant(100),
      },
    ]);
    expect(projected.news).toEqual([]);
  });

  it("given one cause when two outcomes cite it then both carry generation one and the root is unchanged", () => {
    const root = recordFactOk(
      emptyVillageArchive(),
      factInput({
        kind: "SALE",
        fields: [field({ attribute: "AMOUNT", value: 10, visibleAt: 100 })],
      }),
    );
    const first = recordFactOk(
      root.archive,
      factInput({
        kind: "PAYMENT",
        occurredAt: 110,
        causes: [root.fact.id],
        fields: [
          field({
            attribute: "VALUE",
            value: 5,
            cause: root.fact.id,
            visibleAt: 110,
          }),
        ],
      }),
    );
    const second = recordFactOk(
      first.archive,
      factInput({
        kind: "DELIVERY",
        occurredAt: 110,
        causes: [root.fact.id],
        fields: [
          field({
            attribute: "FLAG",
            value: 1,
            cause: root.fact.id,
            visibleAt: 110,
          }),
        ],
      }),
    );

    expect(second.archive.facts.map((entry) => entry.generation)).toEqual([0, 1, 1]);
    expect(second.archive.facts[0]).toEqual(root.fact);
    expect(second.archive.facts[1]?.causes).toEqual([root.fact.id]);
    expect(second.archive.facts[2]?.causes).toEqual([root.fact.id]);
    expect(second.archive.facts[1]?.fields[0]?.cause).toBe(root.fact.id);
    expect(second.archive.facts[2]?.fields[0]?.cause).toBe(root.fact.id);
  });

  it("given a malformed archive whose facts cite each other when parsing then it is refused as a future reference", () => {
    const parsed = parseVillageArchive(circularArchiveRaw());

    expect(parsed).toMatchObject({
      ok: false,
      error: { code: "FUTURE_REFERENCE", fact: 0, reference: 1 },
    });
  });

  it("given a cause that was not yet consolidated when consolidating then it is refused as a future reference", () => {
    const failure = recordFactError(
      emptyVillageArchive(),
      factInput({
        causes: [7],
        fields: [field({ attribute: "AMOUNT", value: 1, visibleAt: 100 })],
      }),
    );

    expect(failure).toMatchObject({ code: "FUTURE_REFERENCE", reference: 7 });
  });

  it("given ten copies of private news when querying the sale before the clause is delivered then only the authorized attribute appears under one root", () => {
    const seed = tenEchoArchive();
    const buyer = projectOk(seed.archive, residentReader(5), 150);

    expect(seed.archive.news).toHaveLength(10);
    expect(new Set(seed.archive.news.map((entry) => entry.lineage.root))).toEqual(
      new Set([seed.saleId]),
    );
    expect(seed.archive.news.map((entry) => entry.lineage.depth)).toEqual([
      0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
    ]);
    expect(
      seed.archive.news.some((entry) => entry.claims.some((claim) => claim.attribute === "TERM")),
    ).toBe(false);
    expect(buyer.facts).toHaveLength(1);
    expect(buyer.facts[0]?.fields.map((item) => item.attribute)).toEqual(["AMOUNT"]);
    expect(buyer.news).toHaveLength(1);
    expect(buyer.news[0]).toMatchObject({
      occurrence: 1,
      perception: { observer: residentId(1), perspective: "DIRECT" },
      receipt: { resident: residentId(5), receivedAt: instant(104) },
      allegedVersion: { version: 1, origin: "DIRECT_HISTORY" },
      lineage: { root: 1, parent: null, depth: 4 },
    });
    expect(buyer.news[0]?.claims.map((item) => item.attribute)).toEqual(["AMOUNT"]);
    expect(JSON.stringify(buyer)).not.toContain("TERM");
    expect(projectOk(seed.archive, residentReader(5), 50).facts).toEqual([]);
    expect(projectOk(seed.archive, residentReader(5), 50).news).toEqual([]);
    expect(projectOk(seed.archive, residentReader(seed.seller), 150).facts[0]?.fields).toHaveLength(
      1,
    );
    expect(
      projectOk(seed.archive, residentReader(seed.seller), 200).facts[0]?.fields.map(
        (item) => item.attribute,
      ),
    ).toEqual(["AMOUNT", "TERM"]);
  });

  it("given a news copy that holds the clause when copying to a recipient without the clause then the clause is not copied", () => {
    const seed = saleArchive();
    const sellerNews = recordNewsOk(
      seed.archive,
      newsInput({
        source: factNewsSource(seed.saleId, "DIRECT", 200),
        recipient: 11,
        receivedAt: 200,
      }),
    );
    const copied = recordNewsOk(
      sellerNews.archive,
      newsInput({ source: newsSource(sellerNews.news.id), recipient: 5, receivedAt: 210 }),
    );

    expect(sellerNews.news.claims.map((item) => item.attribute)).toEqual(["AMOUNT", "TERM"]);
    expect(copied.news.claims.map((item) => item.attribute)).toEqual(["AMOUNT"]);
    expect(copied.news.lineage.parent).toBe(sellerNews.news.id);
  });

  it("given a recipient with no authorized field when recording news then the copy is refused as prohibited", () => {
    const seed = saleArchive();
    const failure = recordNewsError(
      seed.archive,
      newsInput({
        source: factNewsSource(seed.saleId, "DIRECT", 100),
        recipient: 30,
        receivedAt: 100,
      }),
    );

    expect(failure).toMatchObject({ code: "PROHIBITED_COPY" });
  });

  it("given private copies with reconstructed and presentation origins when projecting then the classification and version survive", () => {
    const seeded = recordFactOk(
      emptyVillageArchive(),
      factInput({
        kind: "SALE",
        fields: [
          field({
            attribute: "AMOUNT",
            value: 9,
            origin: "DIRECT_HISTORY",
            readers: [residentReader(1), residentReader(2)],
            visibleAt: 100,
          }),
          field({
            attribute: "TERM",
            value: 1,
            origin: "RECONSTRUCTED",
            readers: [residentReader(1), residentReader(2)],
            visibleAt: 100,
          }),
        ],
      }),
    );
    const first = recordNewsOk(
      seeded.archive,
      newsInput({
        source: factNewsSource(seeded.fact.id, "DIRECT", 100),
        recipient: 1,
        receivedAt: 100,
        versionOrigin: "PRESENTATION_HYPOTHESIS",
      }),
    );
    const copy = recordNewsOk(
      first.archive,
      newsInput({
        source: newsSource(first.news.id),
        recipient: 2,
        receivedAt: 110,
        version: 2,
        versionOrigin: "RECONSTRUCTED",
      }),
    );
    const projected = projectOk(copy.archive, residentReader(2), 120);

    expect(copy.archive.news[0]?.allegedVersion.origin).toBe("PRESENTATION_HYPOTHESIS");
    expect(copy.archive.news[1]?.allegedVersion).toEqual({
      version: 2,
      origin: "RECONSTRUCTED",
    });
    expect(projected.facts[0]?.fields.map((item) => [item.attribute, item.origin])).toEqual([
      ["AMOUNT", "DIRECT_HISTORY"],
      ["TERM", "RECONSTRUCTED"],
    ]);
    expect(projected.news[0]?.claims.map((item) => [item.attribute, item.origin])).toEqual([
      ["AMOUNT", "DIRECT_HISTORY"],
      ["TERM", "RECONSTRUCTED"],
    ]);
    expect(projected.projectionVersion).toBe(ARCHIVE_PROJECTION_VERSION);
    expect(archiveProjectionSchema.safeParse(projected).success).toBe(true);
  });

  it("given a technical diagnostic when projecting then it stays outside the facts and news of the projection", () => {
    const seed = saleArchive();
    const noted = recordDiagnosticOk(seed.archive, {
      at: archiveInstant(120),
      code: "INCOMPLETE_OBSERVATION",
      fact: seed.saleId,
      news: null,
      field: "observation",
    });
    const projected = projectOk(noted, ARCHIVIST, 150);

    expect(noted.diagnostics).toHaveLength(1);
    expect(projected.facts).toHaveLength(1);
    expect(projected.news).toEqual([]);
    expect(projected).not.toHaveProperty("diagnostics");
    expect(JSON.stringify(projected)).not.toContain("INCOMPLETE_OBSERVATION");
  });

  it("given a canonical archive when parsing then a valid document round-trips and an unknown version is refused", () => {
    const archive = saleArchive().archive;

    expect(parseVillageArchive(archive)).toEqual({ ok: true, value: archive });
    expect(
      parseVillageArchive({ ...archive, formatVersion: ARCHIVE_FORMAT_VERSION + 1 }),
    ).toMatchObject({ ok: false, error: { code: "UNSUPPORTED_ARCHIVE_VERSION" } });
    expect(parseVillageArchive({ ...archive, facts: "broken" })).toMatchObject({
      ok: false,
      error: { code: "INVALID_ARCHIVE" },
    });
  });
});

it("given an eligible recipient without a receipt when reading the archive then a death notice remains private", () => {
  const readers = [ARCHIVIST, residentReader(3)];
  const entry = recordFactOk(
    emptyVillageArchive(),
    factInput({ kind: "DEATH", fields: [field({ attribute: "DEATH_NOTICE", readers })] }),
  );
  expect(projectOk(entry.archive, residentReader(3), 300).facts).toEqual([]);
  expect(projectOk(entry.archive, ARCHIVIST, 300).facts).toHaveLength(1);
});
