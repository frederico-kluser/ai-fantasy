import { expect, it } from "vitest";
import { summarizePilot } from "./pilot-report.ts";
import { synthetic } from "./pilot-stream-fixture.ts";
import { seriesTable, cutTable } from "./pilot-tables.ts";

it("given an intact synthetic capture when freezing then aggregate every pair exactly once", () => {
  const result = summarizePilot(synthetic(false));
  expect(result.completed).toBe(60);
  expect(result.cells).toHaveLength(12);
  expect(result.cells[0]?.stats.combinedOn.mean).toBe(3);
  expect(result.cells[0]?.ids).toHaveLength(5);
});
it("given warm reads relabelled as cold when freezing then even identical durations cannot mask the swap", () => {
  expect(() => summarizePilot(synthetic(true))).toThrow(/ORDER/);
});
it("given twelve invented openings when exporting then give three cuts per block and no individual timing", () => {
  const result = summarizePilot(synthetic(false));
  expect(cutTable(result).trim().split("\n")).toHaveLength(37);
  expect(seriesTable(result)).toContain(",5,combinedOn,3.000000,");
  expect(seriesTable(result)).not.toContain("-R1");
});

it("given a corrupted reference when the same displacement affects both arms then reject the wrong draw", () => {
  const forged = synthetic(false).replaceAll('"instant":15638400', '"instant":15638401');
  expect(() => summarizePilot(forged)).toThrow(/DRAW_TIME/);
});
it("given a relabelled delta when the paired cost no longer closes then reject the report", () => {
  const forged = synthetic(false).replace('"deltaMs":0', '"deltaMs":10');
  expect(() => summarizePilot(forged)).toThrow(/DELTA/);
});
it("given a missing pair when a valid closing marker follows then still reject the run", () => {
  const stream = synthetic(false).split("\n");
  stream.splice(-3, 2);
  expect(() => summarizePilot(stream.join("\n"))).toThrow();
});
