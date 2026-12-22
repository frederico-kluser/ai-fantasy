import { describe, expect, it } from "vitest";

import { hashState } from "../session/hash.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { indexVillageClaims } from "./claims.ts";
import { value } from "../../test/support/village.ts";
import {
  echoes,
  paymentClaims,
  successiveVersions,
  tooManyWitnesses,
} from "../../test/support/village-claims.ts";

const cut = { resident: 3, proposition: 7, at: 100 };

function open(data: ReturnType<typeof echoes>) {
  return value(indexVillageClaims(data.archive, data.document, data.impressions));
}

describe("village claim revision (PSI-02)", () => {
  it("given a report returning to its observer when the attribution survives then only the witness contributes", () => {
    const book = paymentClaims();
    const a = book.witness(1);
    const b = book.tell(a, 2);
    const c = book.tell(b, 3, { cue: "CITED" });
    book.tell(c, 1, { cue: "CITED" });
    const index = open(book.snapshot());
    const heard = value(index.read(cut));
    const returned = value(index.read({ ...cut, resident: 1 }));

    expect(heard.alternatives).toMatchObject([
      { version: 1, support: 4160, evidence: [{ channel: "REPORT", origin: 1, reportedBy: 2 }] },
    ]);
    expect(returned.alternatives).toMatchObject([
      { version: 1, support: 10000, evidence: [{ channel: "OBSERVATION", origin: 1 }] },
    ]);
    expect(index.diagnostics).toMatchObject([{ root: a }, { root: a }, { root: a }, { root: a }]);
  });

  it("given ten anonymous echoes when reviewing then one uncertain contribution remains and the author is absent", () => {
    const index = open(echoes(70, 1));
    expect(value(index.read(cut))).toEqual({
      projectionVersion: 1,
      resident: 3,
      proposition: 7,
      cut: 100,
      standing: "ACCEPTED",
      reason: "CLEAR",
      acceptedVersion: 1,
      alternatives: [
        {
          version: 1,
          support: 5200,
          evidence: [
            {
              channel: "REPORT",
              origin: null,
              reportedBy: null,
              receivedAt: 100,
              strength: 5200,
            },
          ],
        },
      ],
    });
    expect(index.diagnostics[11]).toMatchObject({
      news: 11,
      root: 0,
      source: 1,
      diagnosis: "RUMOR",
      author: { kind: "RESIDENT", resident: 70 },
    });
  });

  it("given identical clues when the hidden author, number of real roots or intent changes then private histories agree", () => {
    const rumor = open(echoes(70, 1));
    const lie = open(echoes(71, 1, "LIE"));
    const mistake = open(echoes(70, 2, "MISTAKE"));

    expect(lie.diagnostics[11]).toMatchObject({
      root: 0,
      diagnosis: "LIE",
      author: { resident: 71 },
    });
    expect(mistake.diagnostics[11]).toMatchObject({ root: 1, diagnosis: "MISTAKE" });
    expect(lie.read(cut)).toEqual(rumor.read(cut));
    expect(mistake.read(cut)).toEqual(rumor.read(cut));
  });

  it("given ten versions from one witness when withdrawing the last then superseded accounts stay withdrawn", () => {
    const index = open(successiveVersions());

    expect(value(index.read(cut)).alternatives).toMatchObject([{ version: 10, support: 5200 }]);
    expect(value(index.read({ ...cut, at: 101 }))).toMatchObject({
      standing: "DOUBT",
      reason: "NO_EVIDENCE",
      alternatives: [],
    });
  });

  it("given an unnamed first speaker when a relay cites the report then only the relay is identifiable", () => {
    const book = paymentClaims();
    const unnamed = book.tell(book.witness(1), 2, { anonymous: true });
    book.tell(unnamed, 3, { cue: "CITED" });
    const result = value(open(book.snapshot()).read(cut));

    expect(result.alternatives).toMatchObject([{ evidence: [{ origin: null, reportedBy: 2 }] }]);
  });

  it("given competing accounts less than one thousand points apart when revising then neither is accepted", () => {
    const book = paymentClaims();
    book.tell(book.witness(1), 3, { trust: 4000 });
    book.tell(book.witness(2), 3, { version: 2 });
    const result = value(open(book.snapshot()).read(cut));

    expect(result).toMatchObject({
      standing: "DOUBT",
      reason: "NARROW_LEAD",
      acceptedVersion: null,
      alternatives: [{ support: 6000 }, { support: 5200 }],
    });
  });

  it("given equally strong independent conflicting speakers when comparing versions then the hearer remains in doubt", () => {
    const book = paymentClaims();
    book.tell(book.witness(1), 3, { version: 2 });
    book.tell(book.witness(2), 3);
    const result = value(open(book.snapshot()).read(cut));

    expect(result).toMatchObject({
      standing: "DOUBT",
      reason: "TIE",
      acceptedVersion: null,
      alternatives: [
        { version: 1, support: 5200 },
        { version: 2, support: 5200 },
      ],
    });
  });

  it("given one identified source and its anonymous replays when weighing reports then the uncertain echoes cannot add a vote", () => {
    const book = paymentClaims();
    const source = book.witness(1);
    book.tell(source, 3, { trust: 4000 });
    book.tell(source, 3, { anonymous: true, cue: "UNKNOWN" });
    const result = value(open(book.snapshot()).read(cut));

    expect(result.alternatives).toMatchObject([{ support: 6000, evidence: [{ origin: 1 }] }]);
  });

  it("given two siblings when only one receives a correction then only that recipient revises the accepted version", () => {
    const book = paymentClaims();
    const source = book.witness(1);
    const target = book.tell(source, 3);
    book.tell(source, 4);
    const prior = open(book.snapshot());
    book.tell(source, 3, { action: "CORRECT", version: 2, target, at: 101 });
    const data = book.snapshot();
    const before = hashState(data.archive);
    const index = open(data);
    const sister = { ...cut, resident: 4, at: 101 };

    expect(value(index.read(cut)).acceptedVersion).toBe(1);
    expect(value(index.read({ ...cut, at: 101 })).acceptedVersion).toBe(2);
    expect(index.read(sister)).toEqual(prior.read(sister));
    expect(value(index.read(sister)).acceptedVersion).toBe(1);
    expect(hashState(data.archive)).toBe(before);
  });

  it("given a retraction of one contribution when another source agrees then that independent source survives", () => {
    const book = paymentClaims();
    const one = book.witness(1);
    const target = book.tell(one, 3);
    book.tell(one, 3);
    book.tell(book.witness(2), 3);
    book.tell(one, 3, { action: "RETRACT", target, at: 101 });
    const result = value(open(book.snapshot()).read({ ...cut, at: 101 }));

    expect(result.acceptedVersion).toBe(1);
    expect(result.alternatives).toMatchObject([{ version: 1, evidence: [{ origin: 2 }] }]);
  });

  it("given a withdrawal and a duplicate report when the hearer loses its only support then no opposite claim appears", () => {
    const book = paymentClaims();
    const one = book.witness(1);
    const target = book.tell(one, 3);
    book.tell(one, 3, { anonymous: true, cue: "UNKNOWN" });
    book.tell(one, 3, { action: "RETRACT", target, at: 101, version: 2 });
    const result = value(open(book.snapshot()).read({ ...cut, at: 101 }));

    expect(result).toMatchObject({
      standing: "DOUBT",
      reason: "NO_EVIDENCE",
      acceptedVersion: null,
      alternatives: [],
    });
  });

  it("given an unrelated speaker when attempting a retraction then another speaker's version stays supported", () => {
    const book = paymentClaims();
    const target = book.tell(book.witness(1), 3);
    book.tell(book.witness(2), 3, { action: "RETRACT", target });
    const result = value(open(book.snapshot()).read(cut));

    expect(result).toMatchObject({ standing: "ACCEPTED", acceptedVersion: 1 });
  });

  it("given a fading relay when the name and then the details disappear then confidence uses only retained evidence", () => {
    const book = paymentClaims();
    book.tell(book.witness(1), 3, { trust: 4000 });
    const index = open(book.snapshot());
    const weak = value(index.read({ ...cut, at: 100 + SECONDS_PER_DAY }));

    expect(weak).toMatchObject({
      standing: "DOUBT",
      reason: "WEAK",
      acceptedVersion: null,
      alternatives: [{ support: 2600, evidence: [{ origin: null, reportedBy: null }] }],
    });
    expect(value(index.read({ ...cut, at: 100 + 2 * SECONDS_PER_DAY })).alternatives).toEqual([]);
  });

  it("given more than sixteen independent sources when reviewing then the limit produces explicit doubt", () => {
    const result = value(open(tooManyWitnesses()).read({ ...cut, resident: 0 }));
    expect(result).toMatchObject({
      standing: "DOUBT",
      reason: "TOO_MANY_SOURCES",
      acceptedVersion: null,
    });
  });

  it("given a versioned claim log when reordered and reopened then receipt order and the private result are stable", () => {
    const data = echoes(70, 1);
    const reversed = { ...data.document, claims: [...data.document.claims].reverse() };
    const reopened = value(
      indexVillageClaims(JSON.parse(JSON.stringify(data.archive)), reversed, data.impressions),
    );

    expect(reopened.read(cut)).toEqual(open(data).read(cut));
    expect(reopened.diagnostics).toEqual(open(data).diagnostics);
  });

  it("given another resident's receipt when using it as a correction target then indexing refuses the batch", () => {
    const book = paymentClaims();
    const first = book.witness(1);
    const target = book.tell(first, 4);
    book.tell(first, 3, { target, action: "RETRACT" });
    const data = book.snapshot();

    expect(indexVillageClaims(data.archive, data.document, data.impressions)).toEqual({
      ok: false,
      error: { code: "INVALID_CLAIMS" },
    });
  });

  it("given a relay when falsely declared as a first-hand observation then the document is refused", () => {
    const book = paymentClaims();
    book.tell(book.witness(1), 3, { action: "OBSERVE", cue: "SELF" });
    const data = book.snapshot();

    expect(indexVillageClaims(data.archive, data.document, data.impressions)).toEqual({
      ok: false,
      error: { code: "INVALID_CLAIMS" },
    });
  });

  it("given unsupported or duplicated evidence when building then no partial index is published", () => {
    const data = echoes(70, 1);
    const invalid = { ok: false, error: { code: "INVALID_CLAIMS" } };
    const duplicate = {
      formatVersion: 1,
      claims: [...data.document.claims, ...data.document.claims],
    };

    expect(indexVillageClaims(data.archive, duplicate)).toEqual(invalid);
    expect(indexVillageClaims(data.archive, { ...data.document, formatVersion: 2 })).toEqual(
      invalid,
    );
    expect(indexVillageClaims(data.archive, data.document, { formatVersion: 9 })).toMatchObject({
      ok: false,
      error: { code: "INVALID_IMPRESSIONS" },
    });
  });

  it("given a global id in the private request when reading then the query cannot bypass the resident's perspective", () => {
    const index = open(echoes(70, 1));
    expect(index.read({ ...cut, news: 0 })).toEqual({ ok: false, error: { code: "INVALID_READ" } });
    expect(index.read({ ...cut, at: -1 })).toEqual({ ok: false, error: { code: "INVALID_READ" } });
    expect(value(index.read({ ...cut, resident: 31 })).alternatives).toEqual([]);
  });
});
