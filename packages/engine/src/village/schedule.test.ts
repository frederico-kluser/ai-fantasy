import { describe, expect, it } from "vitest";

import {
  DEFAULT_SCHEDULE_LIMITS,
  compareScheduleEntries,
  emptyAgenda,
  nextEntry,
  scheduleEvent,
  type ScheduleEntry,
} from "./schedule.ts";
import { runInstant } from "./schedule-run.ts";
import {
  cancel,
  failure,
  factId,
  noChildren,
  processedKeys,
  reschedule,
  rescheduleSelfForever,
  rescheduleSelfOnce,
  run,
  schedule,
  scheduleAll,
  scheduleChildFrom,
  scheduleChildren,
  scheduleFutureThenCycle,
  type ScheduleSpec,
} from "../../test/support/village-schedule.ts";
import { instant } from "../../test/support/village.ts";

describe("village schedule queue (TEM-03)", () => {
  it("given a deadline and a transfer at the same instant when running then the transfer phase comes first", () => {
    const withDeadline = schedule(emptyAgenda(), 3, 1_000, "ASSESS_OVERDUE");
    const both = schedule(withDeadline.agenda, 7, 1_000, "SETTLE_TRANSFERS");

    const result = run(both.agenda, 1_000, noChildren);

    expect(processedKeys(result.processed)).toEqual(["7:1", "3:1"]);
    expect(result.agenda.entries).toEqual([]);
  });

  it("given entries duplicated across the key when comparing then phase, id and revision break the tie in order", () => {
    const base: ScheduleEntry = {
      eventId: factId(5),
      revision: 1,
      instant: instant(10),
      wave: 0,
      phase: "SETTLE_TRANSFERS",
      cause: null,
    };
    const phaseEarlier: ScheduleEntry = { ...base, phase: "APPLY_SHOCKS", eventId: factId(99) };
    const lowerId: ScheduleEntry = { ...base, eventId: factId(4) };
    const higherRevision: ScheduleEntry = { ...base, revision: 2 };
    const laterWave: ScheduleEntry = { ...base, wave: 1, phase: "CLOSE_INTERVALS" };
    const laterInstant: ScheduleEntry = { ...base, instant: instant(11) };
    const entries = [laterInstant, laterWave, higherRevision, base, lowerId, phaseEarlier];

    expect([...entries].sort(compareScheduleEntries)).toEqual([
      phaseEarlier,
      lowerId,
      base,
      higherRevision,
      laterWave,
      laterInstant,
    ]);
  });

  it("given an alarm cancelled twice when cancelling then the second cancel is innocuous and the alarm never fires", () => {
    const start = schedule(emptyAgenda(), 3, 50, "CLOSE_INTERVALS");
    const first = cancel(start.agenda, 3, 1);
    const second = cancel(first.agenda, 3, 1);

    const after = run(first.agenda, 50, noChildren);

    expect([first.outcome, second.outcome]).toEqual(["CANCELLED", "ALREADY_CANCELLED"]);
    expect(second.agenda).toEqual(first.agenda);
    expect(first.agenda.entries).toEqual([]);
    expect(after.processed).toEqual([]);
  });

  it("given an event rescheduled to a later second when its old second runs then the old revision never fires and the new one does", () => {
    const start = schedule(emptyAgenda(), 4, 100, "SETTLE_TRANSFERS");
    const moved = reschedule(start.agenda, 4, 1, 200, "SETTLE_TRANSFERS");

    const oldSecond = run(moved.agenda, 100, noChildren);
    const newSecond = run(moved.agenda, 200, noChildren);

    expect(moved.entry).toMatchObject({ revision: 2, instant: instant(200), wave: 0 });
    expect(moved.agenda.entries).toHaveLength(1);
    expect(oldSecond.processed).toEqual([]);
    expect(processedKeys(newSecond.processed)).toEqual(["4:2"]);
  });

  it("given an event rescheduling itself without advancing time when running then it fires on the next wave once", () => {
    const start = schedule(emptyAgenda(), 1, 10, "ARBITRATE");

    const result = run(start.agenda, 10, rescheduleSelfOnce);

    expect(processedKeys(result.processed)).toEqual(["1:1", "1:2"]);
    expect(result.processed.map((entry) => [entry.instant, entry.wave])).toEqual([
      [instant(10), 0],
      [instant(10), 1],
    ]);
    expect(result.agenda.entries).toEqual([]);
  });

  it("given a rule that schedules a child in an earlier phase at the same instant when running then the child waits for the next wave", () => {
    const start = schedule(emptyAgenda(), 0, 20, "ARBITRATE");

    const result = run(start.agenda, 20, scheduleChildFrom(0, 1, "CLOSE_INTERVALS"));

    expect(processedKeys(result.processed)).toEqual(["0:1", "1:1"]);
    expect(result.processed.map((entry) => entry.wave)).toEqual([0, 1]);
    expect(result.agenda.entries).toEqual([]);
  });

  it("given the last second of a day and an event on the next second when inserting in reverse then both agendas match through 86.399", () => {
    const specs: readonly ScheduleSpec[] = [
      { eventId: 5, at: 86_399, phase: "SETTLE_TRANSFERS" },
      { eventId: 2, at: 86_399, phase: "ASSESS_OVERDUE" },
      { eventId: 1, at: 86_400, phase: "CLOSE_INTERVALS" },
    ];
    const forward = scheduleAll(emptyAgenda(), specs);
    const backward = scheduleAll(emptyAgenda(), [...specs].reverse());

    const lastForward = run(forward, 86_399, noChildren);
    const lastBackward = run(backward, 86_399, noChildren);

    expect(forward).toEqual(backward);
    expect(processedKeys(lastForward.processed)).toEqual(["5:1", "2:1"]);
    expect(lastForward.agenda).toEqual(lastBackward.agenda);
    expect(nextEntry(lastForward.agenda)).toMatchObject({
      eventId: factId(1),
      instant: instant(86_400),
    });
  });

  it("given a rescheduled event at 86.399 when cancelling its previous revision then the stale cancel changes nothing", () => {
    const start = schedule(emptyAgenda(), 6, 86_399, "ASSESS_OVERDUE");
    const moved = reschedule(start.agenda, 6, 1, 86_399, "ASSESS_OVERDUE");

    const stale = cancel(moved.agenda, 6, 1);
    const result = run(stale.agenda, 86_399, noChildren);

    expect(stale.outcome).toBe("STALE");
    expect(stale.agenda).toEqual(moved.agenda);
    expect(processedKeys(result.processed)).toEqual(["6:2"]);
  });

  it("given an instant cycle at 86.399 when the wave limit is reached then it returns the cause chain and previous revision without publishing partial state", () => {
    const start = schedule(emptyAgenda(), 5, 86_399, "SETTLE_TRANSFERS");
    const moved = reschedule(start.agenda, 5, 1, 86_399, "SETTLE_TRANSFERS");

    const failed = failure(
      runInstant(
        moved.agenda,
        instant(86_399),
        scheduleFutureThenCycle(9, 90_000, "CLOSE_INTERVALS"),
      ),
    );

    expect(failed).toMatchObject({
      code: "CASCADE_LIMIT",
      eventId: factId(5),
      instant: instant(86_399),
      previousRevision: 65,
    });
    expect(failed.chain).toHaveLength(64);
    expect(failed.chain?.[0]).toEqual({ eventId: factId(5), revision: 2 });
    expect(failed.chain?.at(-1)).toEqual({ eventId: factId(5), revision: 65 });
    expect(moved.agenda.entries).toHaveLength(1);
    expect(moved.agenda.entries.map((entry) => entry.eventId)).toEqual([factId(5)]);
    expect(nextEntry(moved.agenda)).toMatchObject({
      eventId: factId(5),
      revision: 2,
      instant: instant(86_399),
      wave: 0,
    });
  });

  it("given two events at one instant when the per-instant event limit is one then scheduling the second is EVENT_LIMIT", () => {
    const limits = { ...DEFAULT_SCHEDULE_LIMITS, maxEventsPerInstant: 1 };
    const first = schedule(emptyAgenda(), 1, 10, "CLOSE_INTERVALS", limits);

    const failed = failure(
      scheduleEvent(
        first.agenda,
        { eventId: factId(2), instant: instant(10), phase: "CLOSE_INTERVALS" },
        limits,
      ),
    );

    expect(failed).toMatchObject({ code: "EVENT_LIMIT", instant: instant(10) });
  });

  it("given a rule that proposes more events for an instant than allowed when running then it is EVENT_LIMIT and the agenda is unchanged", () => {
    const limits = { ...DEFAULT_SCHEDULE_LIMITS, maxEventsPerInstant: 2 };
    const start = schedule(emptyAgenda(), 0, 30, "APPLY_SHOCKS", limits);

    const failed = failure(runInstant(start.agenda, instant(30), scheduleChildren([1, 2]), limits));

    expect(failed.code).toBe("EVENT_LIMIT");
    expect(start.agenda.entries).toHaveLength(1);
  });

  it("given a rule with more children than allowed when running then it is CHILD_LIMIT and the agenda is unchanged", () => {
    const limits = { ...DEFAULT_SCHEDULE_LIMITS, maxChildrenPerEvent: 1 };
    const start = schedule(emptyAgenda(), 0, 40, "CLOSE_INTERVALS", limits);

    const failed = failure(runInstant(start.agenda, instant(40), scheduleChildren([1, 2]), limits));

    expect(failed).toMatchObject({ code: "CHILD_LIMIT", eventId: factId(0) });
    expect(start.agenda.entries).toHaveLength(1);
  });

  it("given a self-rescheduling event at 86.399 when running forever then it ends with CASCADE_LIMIT and leaves the event pending at 86.399", () => {
    const start = schedule(emptyAgenda(), 8, 86_399, "SETTLE_TRANSFERS");

    const failed = failure(runInstant(start.agenda, instant(86_399), rescheduleSelfForever));

    expect(failed).toMatchObject({ code: "CASCADE_LIMIT", previousRevision: 64 });
    expect(start.agenda.entries).toHaveLength(1);
    expect(nextEntry(start.agenda)).toMatchObject({
      eventId: factId(8),
      revision: 1,
      instant: instant(86_399),
      wave: 0,
    });
  });
});
