import { itemAt } from "../domain/lookup.ts";
import { it, expect } from "vitest";
import { value, instant } from "../../test/support/village.ts";
import {
  END,
  WAGE,
  DISASTER,
  ACCIDENT,
  example,
  mortalityContext,
  message,
} from "../../test/support/village-mortality.ts";
import { mortalityAt, canActAt } from "./mortality.ts";
import { projectOk, residentReader, tenEchoArchive } from "../../test/support/village-archive.ts";
import { exposureThreshold, exposedSeconds } from "./mortality-risk.ts";

function at(cut: number, changes: Record<string, unknown> = {}) {
  return value(mortalityAt(mortalityContext(), { ...example, ...changes }, instant(cut)));
}

it("given an earned shift when death precedes payday then the estate retains the wage, debt, balance and title", () => {
  const result = at(86400);
  expect(result.terminal).toMatchObject({ resident: 0, at: END, fact: 720, cause: "ACCIDENT" });
  expect(result.estate).toMatchObject({
    resident: 0,
    death: 720,
    accounts: [0],
    payments: [WAGE],
    obligations: [{ debtor: 0, outstanding: 7 }],
    dependents: [2],
  });
  expect(result.estate?.rights).toContainEqual(
    expect.objectContaining({ place: 0, kind: "TITLE" }),
  );
  expect(result.estate?.balances).toContainEqual({
    resource: 0,
    amount: 27,
    reserved: 0,
    free: 27,
  });
});

it("given an active job and new offers when the terminal instant is reached then no later action can start", () => {
  const result = at(86400);
  expect(result.agenda).toEqual([
    { eventId: 700, status: "COMPLETED", seconds: 5400 },
    { eventId: 701, status: "INTERRUPTED", seconds: 1800 },
    { eventId: 702, status: "CANCELLED", seconds: 0 },
  ]);
  expect(canActAt(result, instant(END - 1))).toBe(true);
  expect(canActAt(result, instant(END))).toBe(false);
  expect(canActAt(result, instant(86400))).toBe(false);
});

it("given two simultaneous causes when reversing inputs then there is one archived death and no further exposure", () => {
  const first = at(END, { shocks: [ACCIDENT, DISASTER] });
  const later = at(86400, { shocks: [DISASTER, ACCIDENT] });
  expect(later.terminal).toEqual(first.terminal);
  expect(later.archive.facts).toHaveLength(1);
  expect(later.archive.facts[0]?.kind).toBe("DEATH");
  expect(later.risk).toEqual(first.risk);
  expect(later.risk.seconds).toBe(7200);
  expect(later.terminal?.contenders).toEqual([710, 711]);
});

it("given an uninformed relative when a relay reaches them then only the new receipt changes the news", () => {
  const before = at(message.at - 1);
  const after = at(message.at);
  expect(before.archive.news).toHaveLength(1);
  expect(after.archive.news).toMatchObject([
    { receipt: { resident: 1, receivedAt: END } },
    { receipt: { resident: 3, receivedAt: message.at }, lineage: { parent: 0 } },
  ]);
  expect(after.archive.facts).toEqual(before.archive.facts);
  expect(after.archive.news[0]).toEqual(before.archive.news[0]);
});

it("given a source without a receipt when relaying bad news then the entire draft is refused", () => {
  const wrong = { ...example, messages: [{ ...message, source: 4 }] };
  expect(mortalityAt(mortalityContext(), wrong, instant(86400))).toEqual({
    ok: false,
    error: { code: "INVALID_NOTICE" },
  });
});

it("given the same death twice when composing the next interval then the ledger cannot publish a second death", () => {
  const old = at(END);
  expect(
    mortalityAt({ ...mortalityContext(), archive: old.archive }, example, instant(86400)),
  ).toEqual({ ok: false, error: { code: "ALREADY_DEAD" } });
});

it("given one choice address when health worsens then only newly exposed seconds consume the higher rate", () => {
  const episode = { fact: 735, resident: 0, from: END - 30, until: END + 90, cause: "ILLNESS" };
  const base = at(END - 1);
  const sick = at(END - 1, { episodes: [episode] });
  expect(sick.risk.threshold).toBe(base.risk.threshold);
  expect(sick.risk.remaining).toBeLessThan(base.risk.remaining);
  expect(sick.risk.segments.at(-1)).toMatchObject({ from: END - 30, until: END - 1 });
});

it("given a posthumous source of work when it claims wages then no unearned transfer reaches the estate", () => {
  const fake = { ...WAGE, eventId: 701 };
  const result = at(86400, { payments: [WAGE, fakeWithId(fake)] });
  expect(result.estate?.payments).toEqual([WAGE]);
});
function fakeWithId(row: typeof WAGE) {
  return { ...row, order: { ...row.order, operationId: 25 } };
}

it("given the two extreme quantiles when computing waiting time then the upper endpoint cannot produce an immediate death", () => {
  expect(exposureThreshold(0)).toBeGreaterThan(500_000_000_000_000);
  expect(exposureThreshold(16_777_215)).toBeGreaterThan(0);
});

const quiet = { ...example, witnesses: [], messages: [], shocks: [], activities: [], payments: [] };

it("given a later archive when the recipient looks back before receiving then no fact or news leaks", () => {
  const result = at(86400);
  const earlier = projectOk(result.archive, residentReader(3), message.at - 1);
  expect(earlier.facts).toEqual([]);
  expect(earlier.news).toEqual([]);
  const later = projectOk(result.archive, residentReader(3), message.at);
  expect(later.facts).toEqual([]);
  expect(later.news).toMatchObject([
    { claims: [{ attribute: "DEATH_NOTICE", subject: { kind: "RESIDENT", resident: 0 } }] },
  ]);
});

it("given earlier private copies when a resident dies then another resident keeps their entire history", () => {
  const { archive } = tenEchoArchive();
  const result = value(mortalityAt({ ...mortalityContext(), archive }, example, instant(86400)));
  expect(result.archive.news.slice(0, 10)).toEqual(archive.news);
  expect(result.archive.facts[0]).toEqual(archive.facts[0]);
  expect(result.archive.news[11]?.lineage).toEqual({ root: 1, parent: 10, depth: 1 });
});

it("given a birthday when one exposure spans multiple stages then the new rate starts on the boundary", () => {
  const result = at(63072000, { ...quiet, resident: 2 });
  expect(result.risk.segments).toMatchObject([
    { step: 1, rates: [20000, 0, 0, 0] },
    { step: 2, rates: [18000, 0, 0, 0] },
  ]);
  expect(result.risk.segments[0]?.until).toBe(result.risk.segments[1]?.from);
});

it("given old age without shocks when a crossing is reached then the preceding second remains eligible", () => {
  const ctx = mortalityContext(15);
  const result = value(mortalityAt(ctx, quiet, instant(3000000000)));
  expect(result.terminal).toMatchObject({ cause: "AGE", source: null, draw: { outcome: 0 } });
  const cut = result.terminal?.at ?? 0;
  const prior = value(mortalityAt(ctx, quiet, instant(cut - 1)));
  expect(prior.terminal).toBeNull();
  expect(prior.risk.remaining).toBeGreaterThan(0);
  expect(prior.risk.remaining).toBeLessThanOrEqual(3000000);
  expect(result.risk.remaining).toBe(0);
});

it("given coincident external and background exits when budget reaches zero then the explicit shock prevails", () => {
  const ctx = mortalityContext(15);
  const age = value(mortalityAt(ctx, quiet, instant(3000000000)));
  const plan = { ...quiet, shocks: [{ ...DISASTER, at: age.terminal?.at }] };
  const result = value(mortalityAt(ctx, plan, instant(3000000000)));
  expect(result.terminal?.cause).toBe("DISASTER");
  expect(result.risk).toEqual(age.risk);
  expect(result.archive.facts).toHaveLength(1);
});

it("given a zero rate when waiting then the full duration remains eligible", () => {
  expect(exposedSeconds(8, 0, 10000)).toBe(10000);
  expect(exposedSeconds(8, 4, 10000)).toBe(2);
  expect(exposedSeconds(9, 4, 10000)).toBe(3);
});

it("given a crossing budget when partitioned then the same units are charged through the cut", () => {
  const left = at(33000, quiet);
  const whole = at(36000, quiet);
  expect(left.risk.remaining - 3000 * 40000).toBe(whole.risk.remaining);
  expect(left.risk.draw).toEqual(whole.risk.draw);
  expect(left.estate).toBeNull();
  expect(canActAt(left, instant(33001))).toBe(false);
});

it("given an opening at the terminal second when a visit starts then the visit has no duration", () => {
  const plan = { ...example, shocks: [{ ...ACCIDENT, at: 28800 }] };
  const result = at(28800, plan);
  expect(result.risk.seconds).toBe(0);
  expect(result.agenda[0]).toEqual({ eventId: 700, status: "CANCELLED", seconds: 0 });
  expect(result.estate?.payments).toEqual([]);
});

it("given a reused care fact when proposing death then the opening remains unchanged", () => {
  const ctx = mortalityContext();
  expect(mortalityAt(ctx, { ...example, fact: 717 }, instant(END))).toEqual({
    ok: false,
    error: { code: "FACT_CONFLICT" },
  });
  expect(ctx.archive.facts).toEqual([]);
});

it("given an already paid operation when settling then the estate refuses duplicate money", () => {
  const paid = { ...WAGE, order: { ...WAGE.order, operationId: 21 } };
  expect(mortalityAt(mortalityContext(), { ...example, payments: [paid] }, instant(END))).toEqual({
    ok: false,
    error: { code: "INVALID_PAYMENT" },
  });
});

it("given a conflicting loan fact when reserving the death id then no event is published", () => {
  const ctx = mortalityContext();
  expect(mortalityAt(ctx, { ...example, fact: 15 }, instant(END))).toEqual({
    ok: false,
    error: { code: "FACT_CONFLICT" },
  });
});

it("given an unknown version when reading mortality then the proposal fails closed", () => {
  expect(mortalityAt(mortalityContext(), { ...example, formatVersion: 2 }, instant(END))).toEqual({
    ok: false,
    error: { code: "INVALID_MORTALITY" },
  });
});

it("given a previously deceased witness when asked to pass a notice then no posthumous message is sent", () => {
  const first = at(28800, {
    ...quiet,
    resident: 1,
    fact: 719,
    shocks: [{ ...ACCIDENT, fact: 716, at: 28800 }],
  });
  const ctx = { ...mortalityContext(), archive: first.archive };
  expect(mortalityAt(ctx, example, instant(86400))).toEqual({
    ok: false,
    error: { code: "INVALID_NOTICE" },
  });
});

it("given a second recipient when learning from a relay then only the earliest valid path supplies the next copy", () => {
  const relay = { source: 3, recipient: 4, at: message.at + 1 };
  const first = at(86400, { messages: [relay, message] });
  const reversed = at(86400, { messages: [message, relay] });
  expect(first.archive.news).toEqual(reversed.archive.news);
  expect(first.archive.news[2]).toMatchObject({
    lineage: { parent: 1, root: 0, depth: 2 },
    receipt: { resident: 4 },
  });
});

it("given work completed on the boundary when the worker dies then the last completed shift is still owed", () => {
  const result = at(END, { activities: [{ kind: "WORK", eventId: 700, from: 28800, until: END }] });
  expect(result.agenda[0]?.status).toBe("COMPLETED");
  expect(result.estate?.payments).toEqual([WAGE]);
});

it("given a forged cut before the opening when estimating risk then no partial projection is emitted", () => {
  expect(mortalityAt(mortalityContext(), example, instant(120))).toEqual({
    ok: false,
    error: { code: "INVALID_OPENING" },
  });
});

it("given a dated identity from another cohort when opening exposure then a conflicting birthday is refused", () => {
  const ctx = mortalityContext();
  const { identities } = ctx.foundation;
  const residents = identities.residents.toSpliced(2, 1, {
    ...itemAt(identities.residents, 2),
    bornAt: instant(-25920001),
  });
  const foundation = { ...ctx.foundation, identities: { ...identities, residents } };
  expect(mortalityAt({ ...ctx, foundation }, example, instant(END))).toEqual({
    ok: false,
    error: { code: "INVALID_OPENING" },
  });
});
