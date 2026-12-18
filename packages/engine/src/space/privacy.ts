/** The acoustic checks used by an autonomous attempt to create privacy. */
import type { CharacterId } from "../domain/ids.ts";
import { cellDistance, type Grid } from "./grid.ts";
import { groundOf, nearestWhere, NONE } from "./ground.ts";
import { earshot, type Listener, type Voice } from "./hearing.ts";

const WHISPER: Voice = { volume: "WHISPER", noise: 0 };
const MAX_APPROACH_TICKS = 6;

/** One chosen listener can hear a whisper completely and the bystanders cannot. */
export function privateWhisper(
  grid: Grid,
  from: number,
  target: CharacterId,
  others: readonly Listener[],
): boolean {
  return (
    others.some(({ id }) => id === target) &&
    others.every(
      ({ id, cell }) => (earshot(grid, WHISPER, from, cell) === "DIRECT") === (id === target),
    )
  );
}

/** Chooses a quiet cell next to the target within a small path cost budget. */
export function privateApproachCell(
  grid: Grid,
  from: number,
  target: Listener,
  others: readonly Listener[],
): number | null {
  const ground = groundOf(
    grid,
    others.map(({ cell }) => cell),
    from,
  );
  const cell = nearestWhere(
    ground,
    from,
    (candidate) =>
      cellDistance(grid, candidate, target.cell) === 1 &&
      privateWhisper(grid, candidate, target.id, others),
    MAX_APPROACH_TICKS,
  );
  return cell === NONE ? null : cell;
}
