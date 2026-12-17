import type { ActLabel } from "@ai-fantasy/engine";

import { PRESETS } from "../../engine/presets.ts";
import type { PlayerLineReading } from "../../engine/player-line-protocol.ts";
import { nameIn } from "../../playground/labels.ts";
import type { NameOf } from "../transcript.ts";

/** A short explanation of what the SOM understood. */
export function readingLabel(reading: PlayerLineReading, nameOf: NameOf): string {
  const { candidate } = reading;
  if (candidate === null) {
    return "outro ato";
  }
  const { targets } = candidate;
  const listeners = targets === "GROUP" ? "grupo" : targets.map(nameOf).join(", ");
  return [
    nameIn(PRESETS.acts, candidate.act),
    nameIn(PRESETS.tones, candidate.tone),
    listeners,
    `intensidade ${String(candidate.intensity / 100)}%`,
  ]
    .filter(Boolean)
    .join(" · ");
}

/** Confirmation needs an explicit cell for an otherwise targetless move. */
export function confirmedAct(
  reading: PlayerLineReading,
  destination: number | null,
): ActLabel | null {
  if (reading.candidate === null || reading.gaps.includes("TOPIC")) {
    return null;
  }
  if (reading.gaps.includes("DESTINATION")) {
    return destination === null ? null : { ...reading.candidate, targets: [], destination };
  }
  return reading.candidate;
}
