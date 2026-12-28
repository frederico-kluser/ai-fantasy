import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { agendaAnswer, agendaRow } from "./native-agenda.ts";
import { answerOf, changedRows } from "./native-rules.ts";

const read = (name: string) =>
  readFileSync(new URL(`../../eval/native/${name}.txt`, import.meta.url), "utf8");
const agenda = (row: string) => agendaAnswer(agendaRow(row.split(" ").map(Number)));
/** One root and one child. Event 1 fires at second 10 and schedules itself again. */
const renewed = "5 10 65536 63 256 2 -1 0 0 1 0 10 6 1 1 1 1 1 10 6";
/** Level 1 of 1 with a remainder of 5/7. It loses 3/7 per second and must fall to -1. */
const full = (target: number, paused: number) =>
  `6 10 ${target} ${paused} 1 0 1 5 -3 7 -3 1 1 0 -1 1`;
/** Campaign 4 publishes revision 1, with root 21 and blocks 31, under request 100. */
const published = "100 0 4 0 1 21 31 31";

describe("agenda references for the native engine", () => {
  it("given the stored agenda and counter rows when recomputing on the prototype then no line changes", () => {
    expect(changedRows(read("history"))).toEqual([]);
  });

  it("given an event that schedules itself again when answering then both revisions were processed", () => {
    const [first, second] = [
      [1, 1, 10, 0, 6, -1],
      [1, 2, 10, 1, 6, 1],
    ];
    expect(answerOf(renewed)).toEqual([2, 0, 0, 1, 1, ...first, ...second]);
  });

  it("given cancellations inside the instant when answering then stale, applied and repeated differ", () => {
    const roots = "-1 0 0 1 0 10 1 -1 0 0 2 0 50 5";
    const children = "1 1 2 2 9 0 0 1 1 2 2 1 0 0 1 1 2 2 1 0 0";
    const outcomes = agenda(`5 10 65536 63 256 5 ${roots} ${children}`)?.slice(3, 8);
    expect(outcomes).toEqual([1, 1, 2, 3, 4]);
  });

  it("given an entry that waited with a later revision when it fires then the count continues", () => {
    const row = "5 10 65536 63 256 2 -1 0 0 1 364 10 6 1 365 1 1 365 86410 6";
    expect(agenda(row)?.slice(-6)).toEqual([1, 366, 86_410, 0, 6, 1]);
  });

  it("given a child without the revision of its cause when answering then the row is refused", () => {
    expect(answerOf(renewed.replace("1 1 1 1 1 10", "1 0 1 1 1 10"))).toBeNull();
  });
});

describe("counter references for the native engine", () => {
  it("given a full level that keeps a remainder when it falls then the remainder delays the threshold", () => {
    expect(answerOf(full(20, 0))).toEqual([15, 1, -1, 0, -1, 4, 1, 0, -1, 1]);
  });

  it("given the same counter paused when answering then nothing moves and the wake is the same", () => {
    expect(answerOf(full(20, 1))).toEqual([10, 2, 15, 0, 1, 5, 0]);
  });

  it("given the same counter closed at its own second when answering then the remainder is dropped", () => {
    expect(answerOf(full(10, 0))).toEqual([10, 0, 13, 0, 1, 0, 0]);
  });

  it("given a threshold without a counter when answering then the row is refused", () => {
    expect(answerOf("6 0 1 0 0 1 0 3 1")).toBeNull();
  });
});

describe("publication references for the native engine", () => {
  it("given the stored publications when recomputing on the prototype then no line changes", () => {
    expect(changedRows(read("archive"))).toEqual([]);
  });

  it("given a confirmed request sent again without its blocks when answering then its receipt returns", () => {
    const next = "101 1 4 21 2 22 42 42";
    const retry = "100 0 9 8 7 6 31 0";
    expect(answerOf(`21 4 0 3 ${published} ${next} ${retry}`)).toEqual([
      ...[2, 22],
      ...[1, 21, 0, 2, 22, 0, 1, 21, 1],
    ]);
  });

  it("given a late request with a missing block when answering then the conflict comes first", () => {
    expect(answerOf(`21 4 0 2 ${published} 101 0 4 0 1 22 32 33`)).toBe(4);
    expect(answerOf(`21 4 0 2 ${published} 101 1 4 21 2 22 32 33`)).toBe(3);
  });
});

describe("recheck of the stored rows", () => {
  it("given results that the prototype does not give when verifying then the lines are reported", () => {
    const late = `21 4 0 2 ${published} 101 0 4 0 1 22 32 33`;
    const wrong = [
      `${renewed} => 0 1`,
      `${renewed} => 9`,
      `${full(20, 0)} => 0 13 1`,
      `${late} => 3`,
    ];
    expect(changedRows(wrong.join("\n"))).toEqual(wrong);
  });

  it("given a rule without a reference program when verifying then the line is skipped", () => {
    expect(changedRows("1 0 => 9")).toEqual([]);
  });

  it("given a row with a missing field when reading then it throws", () => {
    expect(() => answerOf(renewed.slice(0, -2))).toThrow("invalid row");
  });
});
