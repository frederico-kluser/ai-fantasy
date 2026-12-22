import { describe, it, expect } from "vitest";
import { instant, value } from "../../test/support/village.ts";
import {
  BOTH,
  EARLY,
  FIRST,
  JOURNAL,
  LATER,
  MEMBER,
  MOVE,
  OPPOSITE,
  PRACTICE,
  THREAT,
  WITHDRAW,
  changedCopy,
  customs,
  link,
} from "../../test/support/village-customs.ts";
import { NOW } from "../../test/support/village-outcomes.ts";
import { BASE, TEACH } from "../../test/support/village-skills.ts";
import { readVillageCustomConduct, villageCustomsAt } from "./index.ts";

function history(context: ReturnType<typeof customs>, input: unknown = JOURNAL, at = NOW) {
  return value(villageCustomsAt(context, input, instant(at)));
}
describe("personal customs and observed conduct", () => {
  it("given a young witness when a trusted caregiver demonstrates a gesture then imitation carries a dated example without private approval", () => {
    const context = customs([], BASE);
    const before = JSON.stringify(context.skills);
    expect(history(context).decisions[0]).toMatchObject({
      approval: 0,
      action: "DO",
      cause: "INFLUENCE",
      example: { by: 2, source: 4, meeting: 50, caregiver: true, prestige: 2 },
    });
    expect(JSON.stringify(context.skills)).toBe(before);
  });
  it("given a disliked gesture when a threat ends then public compliance stops without a change in approval", () => {
    const context = customs([THREAT, WITHDRAW]);
    const view = history(context);
    expect(view.decisions).toMatchObject([
      {
        approval: -3,
        pressure: 5,
        score: 2,
        action: "DO",
        cause: "COERCION",
        norms: [{ norm: 1, founder: 2, cause: 1, stance: "CONFORM" }],
      },
      {
        approval: -3,
        pressure: 0,
        score: -3,
        action: "REFUSE",
        cause: "EXPERIENCE",
        experience: { operation: 8 },
        norms: [{ norm: 1, cause: 2, stance: "DISSENT" }],
      },
    ]);
    expect(value(readVillageCustomConduct(view, { observer: 1, at: EARLY }))).toEqual([
      { resident: 0, at: EARLY, meeting: 90, practice: 1, action: "DO" },
    ]);
    expect(value(readVillageCustomConduct(view, { observer: 3, at: NOW }))).toEqual([]);
  });
  it("given opposed norms when one group is isolated then only experienced membership contributes", () => {
    const context = customs([OPPOSITE, THREAT], [...BASE, TEACH]);
    const remote = { ...JOURNAL, memberships: BOTH.slice(1) };
    expect(history(context, remote).decisions[0]).toMatchObject({
      pressure: -5,
      action: "REFUSE",
      norms: [{ norm: 2, stance: "CONFORM" }],
    });
    expect(history(context).decisions[0]).toMatchObject({
      pressure: 0,
      action: "DO",
      norms: [
        { norm: 1, stance: "CONFORM" },
        { norm: 2, stance: "DISSENT" },
      ],
    });
  });
  it("given departure and readmission when replayed then old sanctions expire without rewriting earlier choices", () => {
    const context = customs([THREAT]);
    const prior = history(context, JOURNAL, EARLY);
    const memberships = [
      { ...MEMBER, id: 5, from: MOVE },
      ...BOTH.slice(1),
      { ...MEMBER, until: MOVE },
    ];
    const moved = { ...JOURNAL, memberships, occasions: [...JOURNAL.occasions].reverse() };
    expect(history(context, moved, EARLY)).toEqual(prior);
    const reopened = history(context, JSON.parse(JSON.stringify(moved)));
    expect(reopened.decisions).toMatchObject([
      { at: EARLY, pressure: 5 },
      { at: LATER, pressure: 0, action: "REFUSE" },
    ]);
  });
  it("given a fragment, another reader, a personal claim and a nonmember when projected then none adds pressure", () => {
    const context = customs([
      { ...THREAT, fragment: true },
      { ...THREAT, hearer: 1 },
      { ...THREAT, outsider: true },
      { ...THREAT, issuer: 1 },
    ]);
    expect(history(context).notices).toEqual([]);
  });
  it("given a threat when a gesture was never observed or is forgotten then pressure cannot grant knowledge", () => {
    const unseen = customs([THREAT], BASE.slice(0, 3));
    expect(history(unseen).decisions[0]).toMatchObject({ action: "WAIT", cause: "UNAVAILABLE" });
    const late = NOW + 2000;
    const context = customs([THREAT], undefined, late);
    const expired = { ...JOURNAL, occasions: [FIRST, { ...FIRST, id: 3, at: late }] };
    expect(history(context, expired, late).decisions).toMatchObject([
      { action: "DO" },
      { action: "WAIT", cause: "UNAVAILABLE" },
    ]);
  });
  it("given a reconciliation custom when the injured party declines direct contact then a threat cannot reopen it", () => {
    const context = customs([THREAT]);
    const meeting = {
      ...JOURNAL,
      practices: [{ ...PRACTICE, kind: "RECONCILE" }],
      occasions: [{ ...FIRST, other: 1 }],
    };
    const contact = [...context.relationships, link(0, 1, EARLY)];
    const closed = history(
      { ...context, relationships: [...contact, link(1, 0, EARLY, true)] },
      meeting,
    );
    const open = history({ ...context, relationships: [...contact, link(1, 0, EARLY)] }, meeting);
    expect(closed.decisions[0]).toMatchObject({ action: "WAIT", cause: "UNAVAILABLE" });
    expect(open.decisions[0]).toMatchObject({ action: "DO", cause: "COERCION" });
    expect(value(readVillageCustomConduct(closed, { observer: 1, at: NOW }))).toEqual([]);
  });
  it("given a past threat when received under a new membership then it cannot renew an earlier sanction", () => {
    const context = customs([{ ...THREAT, issuedAt: THREAT.at, at: MOVE }]);
    const memberships = [
      ...BOTH.slice(1),
      { ...MEMBER, until: MOVE },
      { ...MEMBER, id: 5, from: MOVE },
    ];
    expect(history(context, { ...JOURNAL, memberships }).notices).toEqual([]);
  });
  it("given an altered copy when projected then it cannot override its direct record", () => {
    expect(history(changedCopy()).notices).toEqual([]);
  });
  it("given an ambiguous or incompatible history when reopened then no partial projection is issued", () => {
    const context = customs();
    const collision = { ...JOURNAL, memberships: [...BOTH, { ...MEMBER, id: 5 }] };
    const conflict = customs([THREAT, { ...WITHDRAW, at: THREAT.at }]);
    expect(villageCustomsAt(context, { ...JOURNAL, formatVersion: 2 }, instant(NOW)).ok).toBe(
      false,
    );
    expect(villageCustomsAt(context, collision, instant(NOW)).ok).toBe(false);
    expect(villageCustomsAt(conflict, JOURNAL, instant(NOW)).ok).toBe(false);
    expect(villageCustomsAt({ ...context, relationships: [] }, JOURNAL, instant(NOW)).ok).toBe(
      false,
    );
  });
});
