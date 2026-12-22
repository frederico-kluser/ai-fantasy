import { describe, expect, it } from "vitest";
import { START, SHIFT, REST, needsState } from "../../test/support/village-needs.ts";
import {
  CHOOSE,
  DAY,
  FINAL,
  PROFILE,
  TOPIC,
  inquiry,
  mind,
  repeatedChoice,
  reports,
  waiting,
} from "../../test/support/village-reflections.ts";
import {
  moveRequest,
  planMoveOk,
  planStays,
  stayRequest,
} from "../../test/support/village-visits.ts";
import { value } from "../../test/support/village.ts";
import { hashState } from "../session/hash.ts";
import { startVillageActivity, advanceVillageNeeds } from "./needs.ts";
import { advanceVillageReflections, createVillageReflections } from "./reflections.ts";

describe("bounded private reflection (PSI-08)", () => {
  it("given regret during work when a minute becomes available then the private thought waits without taking the wage", () => {
    const shift = value(startVillageActivity(needsState(), SHIFT));
    const context = mind(shift, "PLAIN", true);
    const state = value(
      createVillageReflections(context, { ...PROFILE, topics: [{ ...TOPIC, motive: "REGRET" }] }),
    );
    const working = value(advanceVillageReflections(state, context, START + 3600));
    expect(working.state.tracks[0]?.due).toMatchObject({ trigger: "SPONTANEOUS", during: "WORK" });
    expect(working.state.spent).toBe(0);
    expect(working.body.ledger.receipts).toMatchObject([
      { operationId: 23, instant: START + 3600 },
    ]);
    const body = value(
      startVillageActivity(working.body, { activity: "WAIT", until: START + 3900 }),
    );
    const free = { ...context, body, emotions: working.emotions };
    const next = value(advanceVillageReflections(working.state, free, START + 3660));
    expect(next.state.events).toMatchObject([
      { motive: "REGRET", during: "WORK", from: START + 3600, until: START + 3660 },
    ]);
    expect(next.state.spent).toBe(60);
    expect(next.body).toEqual(value(advanceVillageNeeds(body, START + 3660)));
  });

  it("given the same concern when deliberately chosen then the earlier minute can leave the interpretation unchanged", () => {
    const context = mind();
    const spontaneous = value(createVillageReflections(context, PROFILE));
    const chosen = value(createVillageReflections(context, { ...PROFILE, changes: [CHOOSE] }));
    const next = value(advanceVillageReflections(chosen, context, START + 60));
    expect(spontaneous.nextAt).toBeGreaterThan(START + 60);
    expect(spontaneous.active).toBeNull();
    expect(next.state.events).toMatchObject([
      { trigger: "CHOSEN", from: START, until: START + 60, outcome: "UNCHANGED", sourceCount: 1 },
    ]);
    expect(next.state.tracks[0]?.repeats).toBe(1);
  });

  it("given one rumor when ruminating ten times then no witness or additional evidence is created", () => {
    const { index, archive } = reports();
    const context = { ...mind(), claims: index };
    const before = hashState(archive);
    const expected = value(index.read(inquiry(FINAL)));
    const initial = value(createVillageReflections(context, PROFILE));
    const end = value(advanceVillageReflections(initial, context, FINAL));
    expect(end.state.events).toHaveLength(10);
    expect(end.state.spent).toBe(600);
    expect(end.state.events.map((event) => event.sourceCount)).toEqual([
      1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    ]);
    expect(end.state.tracks[0]).toMatchObject({ repeats: 10, rate: 12500 });
    expect(value(index.read(inquiry(FINAL)))).toEqual(expected);
    expect(value(index.read(inquiry(FINAL, 2))).reason).toBe("NO_EVIDENCE");
    expect(hashState(archive)).toBe(before);
    expect(end.body.visits).toEqual(context.body.visits);
    expect(end.state.nextAt).toBe(5 * DAY);
  });

  it("given competing private topics when both are chosen then time and the daily cap belong to one resident", () => {
    const context = mind(waiting(), "PAIR");
    const other = { ...TOPIC, proposition: 8 };
    const changes = [{ ...CHOOSE, proposition: 8 }, CHOOSE, { ...CHOOSE, at: START + 900 }];
    const a = { ...PROFILE, topics: [TOPIC, other], changes };
    const b = { ...PROFILE, topics: [other, TOPIC], changes: [...changes].reverse() };
    const first = value(createVillageReflections(context, a));
    const final = value(advanceVillageReflections(first, context, DAY - 1));
    expect(value(createVillageReflections(context, b))).toStrictEqual(first);
    expect(final.state.events).toMatchObject([
      { proposition: 7, from: START, until: START + 60 },
      { proposition: 8, from: START + 660, until: START + 720 },
    ]);
    expect(final.state.spent).toBe(120);
    expect(final.state.nextAt).toBe(DAY);
  });

  it("given irregular cuts and JSON reloads when a day passes then the pending threshold and entire continuation agree", () => {
    const context = mind(waiting(), "PLAIN", true);
    const initial = value(createVillageReflections(context, PROFILE));
    const direct = value(advanceVillageReflections(initial, context, START + DAY));
    const early = value(advanceVillageReflections(initial, context, START + 7));
    const first = { ...early, claims: context.claims };
    const half = value(
      advanceVillageReflections(JSON.parse(JSON.stringify(early.state)), first, START + 43200),
    );
    const last = { ...half, claims: context.claims };
    const resumed = value(
      advanceVillageReflections(JSON.parse(JSON.stringify(half.state)), last, START + DAY),
    );
    expect(early.state.tracks[0]?.receipt).toStrictEqual(initial.tracks[0]?.receipt);
    expect(early.state.nextAt).toBe(initial.nextAt);
    expect(resumed).toStrictEqual(direct);
    expect(hashState(resumed)).toBe(hashState(direct));
  });

  it("given a cut inside a thought when restored then only the remaining seconds are charged", () => {
    const context = mind();
    const initial = value(createVillageReflections(context, { ...PROFILE, changes: [CHOOSE] }));
    const partial = value(advanceVillageReflections(initial, context, START + 37));
    const restored = value(
      advanceVillageReflections(
        JSON.parse(JSON.stringify(partial.state)),
        { ...partial, claims: context.claims },
        START + 60,
      ),
    );
    expect(partial.state.spent).toBe(37);
    expect(partial.state.events).toEqual([]);
    expect(restored.state.spent).toBe(60);
    expect(restored.state.events).toHaveLength(1);
    expect(restored).toEqual(value(advanceVillageReflections(initial, context, START + 60)));
  });

  it("given a repeated source when a private correction arrives then only the correction supplies a new version", () => {
    const echo = mind(waiting(), "ECHO");
    const correction = mind(waiting(), "CORRECT");
    const a = value(createVillageReflections(echo, repeatedChoice()));
    const b = value(createVillageReflections(correction, repeatedChoice()));
    const unchanged = value(advanceVillageReflections(a, echo, START + 720));
    const changed = value(advanceVillageReflections(b, correction, START + 720));
    expect(a).toEqual(b);
    expect(unchanged.state.events[1]).toMatchObject({
      outcome: "UNCHANGED",
      hypothesis: 1,
      sourceCount: 1,
    });
    expect(unchanged.state.tracks[0]?.repeats).toBe(2);
    expect(changed.state.events[1]).toMatchObject({
      outcome: "RECONSIDERED",
      hypothesis: 2,
      sourceCount: 1,
    });
    expect(changed.state.tracks[0]?.repeats).toBe(1);
  });

  it("given a retracted source when the chosen minute arrives then the ungrounded topic cannot consume more time", () => {
    const context = mind(waiting(), "RETRACT");
    const initial = value(createVillageReflections(context, repeatedChoice()));
    const end = value(advanceVillageReflections(initial, context, START + 5000));
    expect(end.state.events).toHaveLength(1);
    expect(end.state.spent).toBe(60);
    expect(end.state.tracks[0]).toMatchObject({ available: false, rate: 0, due: null });
    expect(end.state.nextAt).toBeNull();
  });

  it("given repeated concerns when pressure and pending status change then only the appropriate rates change", () => {
    const context = mind();
    const stressed = mind(waiting(), "PLAIN", true);
    const profile = { ...PROFILE, style: "DAMPED", changes: [CHOOSE] };
    const initial = value(createVillageReflections(context, profile));
    const tense = value(createVillageReflections(stressed, profile));
    const after = value(advanceVillageReflections(initial, context, START + 60));
    const resolved = value(
      createVillageReflections(context, {
        ...PROFILE,
        changes: [CHOOSE, { ...CHOOSE, at: START + 60, kind: "RESOLVE" }],
      }),
    );
    expect(initial.tracks[0]?.rate).toBe(12500);
    expect(tense.tracks[0]?.rate).toBe(14500);
    expect(after.state.tracks[0]?.rate).toBe(6250);
    expect(
      value(advanceVillageReflections(resolved, context, START + 60)).state.tracks[0]?.rate,
    ).toBe(5000);
  });

  it("given sustained rumination when the person rests then the free minute is not drawn from sleep", () => {
    const waitingBody = value(
      startVillageActivity(needsState(), { activity: "WAIT", until: START + 60 }),
    );
    const context = mind(waitingBody);
    const initial = value(createVillageReflections(context, { ...PROFILE, changes: [CHOOSE] }));
    const first = value(advanceVillageReflections(initial, context, START + 60));
    const body = value(startVillageActivity(first.body, REST));
    const asleep = value(
      advanceVillageReflections(
        first.state,
        { ...context, body, emotions: first.emotions },
        START + 3600,
      ),
    );
    expect(first.state.tracks[0]?.rate).toBe(12500);
    expect(asleep.state.tracks[0]?.rate).toBe(6250);
    expect(asleep.state.events).toEqual(first.state.events);
    expect(asleep.state.spent).toBe(60);
  });

  it("given transit followed by a visit when choosing a reflection then it waits for the first full free minute", () => {
    const needs = needsState();
    const arrival = planStays(needs.foundation, [
      stayRequest(45, 0, 4, "VISIT", [START + 3600, START + 3900]),
    ]);
    const visits = planMoveOk(needs.foundation, arrival, moveRequest(46, 0, [0, 4], 21600, 10800));
    const body = value(
      startVillageActivity({ ...needs, visits }, { activity: "WAIT", until: START + 4200 }),
    );
    const context = mind(body);
    const start = value(createVillageReflections(context, { ...PROFILE, changes: [CHOOSE] }));
    const end = value(advanceVillageReflections(start, context, START + 3960));
    expect(end.state.events).toMatchObject([{ from: START + 3900, until: START + 3960 }]);
  });

  it("given an urgent wake inside a planned minute when waiting then no reflection is prepaid", () => {
    const body = value(
      startVillageActivity(needsState({ thirst: 7499 }), { activity: "WAIT", until: START + 120 }),
    );
    const context = mind(body);
    const start = value(createVillageReflections(context, { ...PROFILE, changes: [CHOOSE] }));
    const end = value(advanceVillageReflections(start, context, START + 120));
    expect(end.state.at).toBe(START + 10);
    expect(end.state.spent).toBe(0);
    expect(end.state.active).toBeNull();
    expect(end.state.tracks[0]?.due).toMatchObject({ trigger: "CHOSEN", at: START });
  });

  it("given another person's evidence or an altered threshold when advancing then no private state is published", () => {
    const context = mind();
    const start = value(createVillageReflections(context, PROFILE));
    const changed = { ...start, tracks: [{ ...start.tracks[0], remaining: 1 }] };
    const other = {
      ...context,
      body: { ...context.body, resident: 1 as typeof context.body.resident },
    };
    expect(createVillageReflections(mind(waiting(), "OTHER"), PROFILE)).toMatchObject({
      ok: false,
      error: { code: "NO_PRIVATE_EVIDENCE" },
    });
    expect(advanceVillageReflections(changed, context, START + 1).ok).toBe(false);
    expect(advanceVillageReflections(start, other, START + 1).ok).toBe(false);
    expect(advanceVillageReflections(start, context, START - 1).ok).toBe(false);
  });

  it("given a correction mid-thought when the original minute ends then the corrected account has not been rehearsed yet", () => {
    const context = mind(waiting(), "CORRECT");
    const topics = [{ ...TOPIC, salience: 0, pending: false }];
    const changes = [
      { ...CHOOSE, at: START + 630 },
      { ...CHOOSE, kind: "REFRESH", at: START + 660 },
    ];
    const start = value(createVillageReflections(context, { ...PROFILE, topics, changes }));
    const end = value(advanceVillageReflections(start, context, START + 690));
    expect(end.state.events).toMatchObject([{ hypothesis: 1, outcome: "UNCHANGED" }]);
    expect(end.state.tracks[0]?.repeats).toBe(0);
  });

  it("given renewed private testimony when refreshing a dormant concern then only the resident's new source can revive it", () => {
    const context = mind(waiting(), "RENEW");
    const changes = [
      ...repeatedChoice().changes,
      { ...CHOOSE, at: START + 860, kind: "REFRESH" },
      { ...CHOOSE, at: START + 900 },
    ];
    const start = value(createVillageReflections(context, { ...PROFILE, changes }));
    const end = value(advanceVillageReflections(start, context, START + 960));
    expect(end.state.events).toMatchObject([
      { hypothesis: 1 },
      { from: START + 900, hypothesis: 2, outcome: "RECONSIDERED", sourceCount: 1 },
    ]);
    expect(end.state.tracks[0]?.repeats).toBe(1);
  });

  it("given midnight during cooldown when choosing again then the next civil day preserves the full pause", () => {
    const context = mind();
    const changes = [
      { ...CHOOSE, at: DAY - 60 },
      { ...CHOOSE, at: DAY },
    ];
    const topics = [{ ...TOPIC, salience: 0, pending: false }];
    const initial = value(createVillageReflections(context, { ...PROFILE, topics, changes }));
    const end = value(advanceVillageReflections(initial, context, DAY + 660));
    expect(end.state.events).toMatchObject([
      { from: DAY - 60, until: DAY },
      { from: DAY + 600, until: DAY + 660 },
    ]);
  });

  it("given simultaneous choice and spontaneous crossing when admitted then one minute and one receipt are consumed", () => {
    const context = mind();
    const spontaneous = value(createVillageReflections(context, PROFILE));
    const changes = [{ ...CHOOSE, at: spontaneous.nextAt }];
    const initial = value(createVillageReflections(context, { ...PROFILE, changes }));
    const end = value(
      advanceVillageReflections(initial, context, (spontaneous.nextAt ?? START) + 60),
    );
    expect(end.state.events).toMatchObject([
      { trigger: "CHOSEN", from: spontaneous.nextAt, receipt: spontaneous.tracks[0]?.receipt },
    ]);
    expect(end.state.spent).toBe(60);
    expect(end.state.tracks[0]?.due).toBeNull();
  });

  it("given inconsistent receipts and occupied time when resealing a save then the semantic checks still reject it", () => {
    const context = mind();
    const initial = value(createVillageReflections(context, { ...PROFILE, changes: [CHOOSE] }));
    const { digest, ...clock } = initial;
    expect(hashState(clock)).toBe(digest);
    const later = { ...clock, active: { ...clock.active, until: START + 600 } };
    const bill = { ...clock, spent: 360 };
    const receipt = { ...clock.active?.receipt, outcome: 999999 };
    const altered = { ...clock, active: { ...clock.active, receipt } };
    expect(
      advanceVillageReflections({ ...later, digest: hashState(later) }, context, START + 7).ok,
    ).toBe(false);
    expect(
      advanceVillageReflections({ ...bill, digest: hashState(bill) }, context, START + 7).ok,
    ).toBe(false);
    expect(
      advanceVillageReflections({ ...altered, digest: hashState(altered) }, context, START + 7).ok,
    ).toBe(false);
  });

  it("given an active spontaneous minute when the same source is refreshed then its consumed impulse does not reenter the queue", () => {
    const context = mind();
    const reference = value(createVillageReflections(context, PROFILE));
    const from = reference.nextAt ?? START;
    const changes = [{ ...CHOOSE, kind: "REFRESH", at: from + 30 }];
    const initial = value(createVillageReflections(context, { ...PROFILE, changes }));
    const end = value(advanceVillageReflections(initial, context, from + 60));
    expect(end.state.tracks[0]?.due).toBeNull();
    expect(end).toStrictEqual(value(advanceVillageReflections(reference, context, from + 60)));
  });

  it("given a finished reflection when another revision never informed its author then the past thought cannot be imported", () => {
    const context = mind();
    const chosen = value(createVillageReflections(context, { ...PROFILE, changes: [CHOOSE] }));
    const { state, body, emotions } = value(advanceVillageReflections(chosen, context, START + 60));
    const wrong = { body, emotions, claims: reports("OTHER").index };
    const compatible = { body, emotions, claims: reports("CORRECT").index };
    expect(advanceVillageReflections(state, compatible, START + 61).ok).toBe(true);
    expect(advanceVillageReflections(state, wrong, START + 61)).toMatchObject({
      ok: false,
      error: { code: "INVALID_REFLECTION" },
    });
  });

  it.each([
    { ...PROFILE, formatVersion: 2 },
    { ...PROFILE, topics: [TOPIC, TOPIC] },
    { ...PROFILE, topics: [{ ...TOPIC, salience: 10001 }] },
    { ...PROFILE, changes: [{ ...CHOOSE, at: START - 1 }] },
    { ...PROFILE, changes: [{ ...CHOOSE, proposition: 9 }] },
    { ...PROFILE, speech: "automatic" },
  ])("given malformed private input %# when opening then the request is rejected", (raw) => {
    expect(createVillageReflections(mind(), raw).ok).toBe(false);
  });
});
