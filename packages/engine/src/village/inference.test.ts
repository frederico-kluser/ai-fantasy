import { describe, expect, it, vi } from "vitest";

import { inferVillageBeliefs } from "./index.ts";
import { value } from "../../test/support/village.ts";
import { paymentClaims } from "../../test/support/village-claims.ts";
import {
  ask,
  citations,
  contradiction,
  cycle,
  first,
  observer,
  relay,
  request,
  second,
  secret,
  simultaneous,
  twoCitations,
  wait,
} from "../../test/support/village-inference.ts";

function decide(changes: object = {}) {
  return value(inferVillageBeliefs(observer(contradiction()), { ...request, ...changes }));
}

describe("private nested beliefs (MEN-01)", () => {
  it("given a bluff contradicted by a stronger account when its speaker is recognized then suspicion carries no proof", () => {
    const result = decide();
    expect(result.observed).toEqual({
      acceptedVersion: 2,
      reason: "CLEAR",
      frequencies: [
        { version: 1, count: 1 },
        { version: 2, count: 1 },
      ],
    });
    expect(result.queries).toMatchObject([
      {
        reason: "COMPLETE",
        estimates: [
          { subject: 1, depth: 1, basis: "POSSIBLE_BLUFF", version: null, confidence: 3900 },
        ],
      },
    ]);
    expect(value(inferVillageBeliefs(observer(contradiction("MISTAKE")), request))).toEqual(result);
  });

  it("given a less perceptive observer when interpreting the same versions then the report is taken literally", () => {
    expect(decide({ perceptiveness: 5000 }).queries).toMatchObject([
      { estimates: [{ basis: "STATED", version: 1, confidence: 3900 }] },
    ]);
  });

  it("given a distrust habit when reading the same contradiction then only the observer's own effective trait moves the threshold", () => {
    const options = { ...request, perceptiveness: 5999 };
    const distrust = observer(contradiction(), 100, 0, true);
    expect(distrust.formation.tracks.trustInOthers.effective).toBeLessThan(0);
    expect(decide(options).queries).toMatchObject([{ estimates: [{ basis: "STATED" }] }]);
    expect(value(inferVillageBeliefs(distrust, options)).queries).toMatchObject([
      { estimates: [{ basis: "POSSIBLE_BLUFF" }] },
    ]);
  });

  it("given only higher self-confidence when attributing a belief then evidence depth and cost stay equal", () => {
    const low = decide({ selfConfidence: 0 });
    const high = decide({ selfConfidence: 10_000 });
    expect(low.queries).toMatchObject([
      { estimates: [{ basis: "POSSIBLE_BLUFF", confidence: 2600 }] },
    ]);
    expect(high.queries).toMatchObject([
      { estimates: [{ basis: "POSSIBLE_BLUFF", confidence: 5200 }] },
    ]);
    expect(high.cost).toEqual(low.cost);
    expect(high.observed).toEqual(low.observed);
  });

  it("given two levels when imagining the listener's belief then the declared story survives the observer's doubt", () => {
    const result = decide({ requests: [second] });
    expect(result.queries).toMatchObject([
      {
        reason: "COMPLETE",
        estimates: [
          { subject: 1, basis: "POSSIBLE_BLUFF", version: null },
          { subject: 0, basis: "EXPECTED_LISTENER", depth: 2, version: 1, confidence: 2925 },
        ],
      },
    ]);
    expect(result.cost).toMatchObject({ used: 3, beliefs: 2, remaining: 61, discarded: 0 });
  });

  it("given a named citation when attributing the source then a third person outside the clue stays unknown", () => {
    const result = value(
      inferVillageBeliefs(observer(relay()), {
        ...request,
        requests: [
          { ...first, path: [1, 2] },
          { ...second, path: [1, 3] },
        ],
      }),
    );
    expect(result.queries).toMatchObject([
      {
        reason: "COMPLETE",
        estimates: [{ subject: 1 }, { subject: 2, basis: "CITED_SOURCE", version: 1 }],
      },
      { reason: "NO_CUE", estimates: [], uncertain: true },
    ]);
  });

  it("given two cited sources through one teller when examining the weaker cue then its own strength is retained", () => {
    const requests = [
      { ...first, path: [1, 2] },
      { ...second, path: [1, 3] },
    ];
    const result = value(inferVillageBeliefs(observer(twoCitations(1)), { ...request, requests }));
    expect(result.observed.frequencies).toEqual([{ version: 1, count: 2 }]);
    expect(result.queries).toMatchObject([
      {
        reason: "COMPLETE",
        estimates: [{ subject: 1 }, { subject: 2, basis: "CITED_SOURCE", confidence: 3240 }],
      },
      {
        reason: "COMPLETE",
        estimates: [{ subject: 1 }, { subject: 3, basis: "CITED_SOURCE", confidence: 2340 }],
      },
    ]);
  });

  it("given contradictory citations from one teller when estimating that teller's belief then the interpretation stays ambiguous", () => {
    const result = value(inferVillageBeliefs(observer(twoCitations(2)), request));
    expect(result.queries).toMatchObject([{ reason: "AMBIGUOUS", uncertain: true, estimates: [] }]);
  });

  it("given sixteen sources and one more when the claim reader reaches its limit then no convenient subset escapes", () => {
    const allowed = value(inferVillageBeliefs(observer(citations(16)), request));
    const refused = value(inferVillageBeliefs(observer(citations(17)), request));
    expect(allowed.observed.frequencies).toEqual([{ version: 1, count: 16 }]);
    expect(allowed.queries).toMatchObject([
      { reason: "COMPLETE", estimates: [{ subject: 1, basis: "STATED" }] },
    ]);
    expect(refused.observed).toEqual({
      frequencies: [],
      reason: "TOO_MANY_SOURCES",
      acceptedVersion: null,
    });
    expect(refused.queries).toMatchObject([{ reason: "NO_CUE", uncertain: true, estimates: [] }]);
  });

  it("given an anonymous report when guessing the sender then the report remains while the sender is unknown", () => {
    const book = paymentClaims();
    book.tell(book.witness(1), 0, { anonymous: true, cue: "UNKNOWN" });
    const result = value(inferVillageBeliefs(observer(book.snapshot()), request));
    expect(result.observed.frequencies).toEqual([{ version: 1, count: 1 }]);
    expect(result.queries).toMatchObject([{ reason: "NO_CUE", estimates: [], uncertain: true }]);
  });

  it("given two secret worlds when looking before the first cue then both private projections are identical", () => {
    const options = {
      ...request,
      requests: [
        { ...first, path: [2] },
        { ...second, path: [2, 0] },
        { ...cycle, path: [2, 0, 2] },
      ],
    };
    const one = secret(1);
    const two = secret(2);
    expect(one.archive).not.toEqual(two.archive);
    const before = value(inferVillageBeliefs(observer(one), options));
    expect(before).toEqual(value(inferVillageBeliefs(observer(two), options)));
    expect(before.observed.frequencies).toEqual([]);
    const after = { ...options, at: 101 };
    expect(value(inferVillageBeliefs(observer(one, 101), after))).not.toEqual(
      value(inferVillageBeliefs(observer(two, 101), after)),
    );
  });

  it("given a cycle between suspicious people when the first hypothesis reappears then it costs one node and returns uncertainty", () => {
    const result = decide({ requests: [cycle] });
    expect(result.queries).toMatchObject([
      { reason: "CYCLE", spent: 3, uncertain: true, estimates: [] },
    ]);
    expect(result.cost).toMatchObject({ used: 4, discarded: 1, beliefs: 3 });
    expect(result.observed).toEqual(decide().observed);
  });

  it.each([
    { intelligence: 0, requests: [first], used: 1 },
    { intelligence: 2500, requests: [second], used: 2 },
    { intelligence: 5000, requests: [cycle], used: 3 },
  ])(
    "given intelligence $intelligence when exceeding personal depth then only perceived frequencies remain",
    ({ intelligence, requests, used }) => {
      const result = decide({ intelligence, requests });
      expect(result.queries).toMatchObject([{ reason: "DEPTH", uncertain: true, estimates: [] }]);
      expect(result.cost.used).toBe(used);
      expect(result.observed.frequencies).toEqual([
        { version: 1, count: 1 },
        { version: 2, count: 1 },
      ]);
    },
  );
});

describe("shared inference budget", () => {
  it("given an imagined question and an attribution when spending six nodes then no budget remains for waiting", () => {
    const result = decide({ limit: 6, requests: [wait, ask, first] });
    expect(result.cost).toEqual({
      limit: 6,
      used: 6,
      remaining: 0,
      beliefs: 2,
      plans: 1,
      responses: 2,
      discarded: 1,
    });
    expect(result.queries).toMatchObject([
      { id: 1, reason: "COMPLETE", spent: 1 },
      {
        id: 4,
        reason: "COMPLETE",
        spent: 4,
        responses: [
          { kind: "REPEAT", version: 1 },
          { kind: "WITHHOLD", version: null },
        ],
      },
      { id: 5, reason: "BUDGET", uncertain: true, spent: 0 },
    ]);
    expect(decide({ limit: 6, requests: [first, ask, wait] })).toEqual(result);
  });

  it("given one missing response node when imagining a question then neither a partial answer nor a speculative belief escapes", () => {
    const result = decide({ limit: 4, requests: [ask] });
    expect(result.cost).toMatchObject({
      used: 4,
      plans: 1,
      responses: 1,
      beliefs: 1,
      discarded: 1,
    });
    expect(result.queries).toMatchObject([
      { reason: "BUDGET", uncertain: true, estimates: [], responses: [] },
    ]);
    expect(result.observed).toEqual(decide().observed);
  });

  it("given a waiting alternative when it consumes one plan node then it makes no assertion about another mind", () => {
    const result = decide({ limit: 2, requests: [wait, { ...first, id: 6 }] });
    expect(result.queries).toMatchObject([
      { reason: "COMPLETE", spent: 1, estimates: [] },
      { reason: "BUDGET", spent: 0 },
    ]);
    expect(result.cost).toMatchObject({ used: 2, beliefs: 0, responses: 0, plans: 1 });
  });

  it("given repeated cycles when a full search consumes sixty-four nodes then the last request cannot start", () => {
    const result = decide({ requests: simultaneous(22, cycle) });
    expect(result.cost).toEqual({
      limit: 64,
      used: 64,
      remaining: 0,
      plans: 0,
      beliefs: 63,
      responses: 0,
      discarded: 22,
    });
    expect(result.queries.at(-2)).toMatchObject({ reason: "CYCLE", spent: 3, estimates: [] });
    expect(result.queries.at(-1)).toMatchObject({ reason: "BUDGET", spent: 0, estimates: [] });
  });

  it("given sixty-four mental queries when charging the root then at most sixty-three can complete", () => {
    const result = decide({ requests: simultaneous(64) });
    expect(result.cost).toEqual({
      limit: 64,
      used: 64,
      remaining: 0,
      plans: 0,
      beliefs: 63,
      responses: 0,
      discarded: 1,
    });
    expect(result.queries.at(-1)).toMatchObject({ reason: "BUDGET", estimates: [], spent: 0 });
  });

  it("given the coordinator's private projection when exploring several alternatives then it reads only the observer once", () => {
    const data = contradiction();
    const signature = JSON.stringify(data);
    const { claims, formation } = observer(data);
    const read = vi.fn(claims.read);
    const result = value(
      inferVillageBeliefs(
        { claims: { read }, formation },
        { ...request, requests: [first, second, cycle, ask] },
      ),
    );
    expect(read).toHaveBeenCalledExactlyOnceWith({ resident: 0, proposition: 7, at: 100 });
    expect(JSON.stringify(data)).toBe(signature);
    expect(result).not.toHaveProperty("diagnostics");
    expect(result).not.toHaveProperty("tracks");
  });

  it("given a mismatched private reading when attempting inference then it fails without exposing that reading", () => {
    const own = observer(contradiction());
    const other = own.claims.read({ resident: 1, proposition: 7, at: 100 });
    expect(
      inferVillageBeliefs({ formation: own.formation, claims: { read: () => other } }, request),
    ).toEqual({ ok: false, error: { code: "INVALID_VIEW" } });
  });

  it.each([
    { formatVersion: 2 },
    { resident: 1 },
    { at: 101 },
    { proposition: 0 },
    { limit: 0 },
    { limit: 65 },
    { perceptiveness: 10_001 },
    { selfConfidence: -1 },
    { intelligence: 1.5 },
    { requests: [first, first] },
    { requests: [{ ...first, path: [] }] },
    { requests: [{ ...first, path: [0] }] },
    { requests: [{ ...first, path: [1, 0, 1, 0] }] },
    { requests: simultaneous(65) },
    { diagnosis: "LIE" },
    { requests: [{ ...ask, privatePlan: 1 }] },
  ])(
    "given invalid or private input $0 when attributing a belief then the view is refused",
    (invalid) => {
      expect(inferVillageBeliefs(observer(contradiction()), { ...request, ...invalid }).ok).toBe(
        false,
      );
    },
  );
});
