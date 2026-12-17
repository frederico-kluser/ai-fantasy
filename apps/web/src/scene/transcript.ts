/** The presentation of the engine's resolved acts (overview §6.2, ai-integration §5.3). */
import { fallbackLine, type RenderedLine } from "@ai-fantasy/ai";
import { TICK_SECONDS } from "@ai-fantasy/engine";

import type { SetupReview } from "../engine/protocol.ts";
import type { PlayerLinePresentation } from "../engine/player-line-protocol.ts";
import type { PresentationEvent } from "../engine/scene-protocol.ts";
import { displayName } from "../playground/labels.ts";

/** A name of a member of the starting cast, including characters who have left. */
export type NameOf = (id: number) => string;

/** One line, gesture, or exit shown in the transcript. */
export interface TranscriptEntry extends RenderedLine {
  readonly id: string;
  readonly step: number;
  readonly tick: number;
  readonly speaker: string | null;
}

/** The names belong to the reviewed setup and remain usable after departures. */
export function nameReader(
  cast: readonly Pick<SetupReview["characters"][number], "id" | "name">[],
): NameOf {
  return (id) => displayName(cast.find((character) => character.id === id)?.name ?? "", id);
}

/** Elapsed simulation time at a tick, in minutes and seconds. */
export function elapsedAt(tick: number): string {
  const seconds = tick * TICK_SECONDS;
  const minutes = Math.floor(seconds / 60);
  return `${String(minutes).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}

/** The stable presentation of one event. */
export function presentEvent(
  event: PresentationEvent,
  nameOf: NameOf,
  step: number,
  staged?: RenderedLine,
  playerLine?: PlayerLinePresentation,
): TranscriptEntry {
  if (event.kind === "CharacterLeft") {
    return {
      id: `exit-${String(event.character)}`,
      step,
      tick: event.tick,
      speaker: null,
      fala: "",
      gesto: `${nameOf(event.character)} saiu da cena.`,
    };
  }
  const { act, tone, targets } = event.label;
  const target = targets !== "GROUP" && targets.length === 1 ? targets[0] : undefined;
  const rendered =
    playerLine?.fact === event.fact
      ? { fala: playerLine.line, gesto: "" }
      : (staged ??
        fallbackLine(act, tone, event.fact, target === undefined ? undefined : nameOf(target)));
  return {
    id: `act-${String(event.fact)}`,
    step,
    tick: event.tick,
    speaker: nameOf(event.author),
    ...rendered,
  };
}
