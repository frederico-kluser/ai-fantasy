import { expect, it } from "vitest";

import { gridOf, idOf } from "../../test/support/space.ts";
import { privateApproachCell, privateWhisper } from "./privacy.ts";

it("given a crowded passage when seeking discretion then a free side of the listener is preferred", () => {
  const grid = gridOf([".....", "....."]);
  const target = { id: idOf(1), cell: 3 };
  const others = [target, { id: idOf(2), cell: 2 }];
  expect(privateWhisper(grid, 8, target.id, others)).toBe(false);
  expect(privateApproachCell(grid, 0, target, others)).toBe(4);
});

it("given occupied cells and a wall when seeking discretion then no route may deliver a private whisper", () => {
  const grid = gridOf(["..#..."]);
  const target = { id: idOf(1), cell: 4 };
  const others = [target, { id: idOf(2), cell: 3 }];
  expect(privateApproachCell(grid, 0, target, others)).toBeNull();
  expect(privateWhisper(grid, 0, idOf(3), others)).toBe(false);
});
