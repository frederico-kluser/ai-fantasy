/** The trait signals emitted by an act (dialogue-acts §10), before the tendency update. */
import type { ActLabel } from "../acts/label.ts";
import type { TraitId } from "../presets/traits.ts";
import { toBipolarBp } from "../domain/bp.ts";
import { BP_SCALE, div } from "../domain/math.ts";

/** The concrete circumstances of the act, read before its consequences. */
export interface TraitSignalInput {
  readonly label: ActLabel;
  readonly fear: number;
  readonly anger: number;
  readonly threat: number;
  readonly owesAnswer: boolean;
  readonly revealsAnotherSecret: boolean;
  readonly interrupts: boolean;
  /** The real valences for the recipient of this response and its own prior act. */
  readonly response: { readonly given: number; readonly received: number } | null;
}

type Signals = Partial<Record<TraitId, number>>;

interface SignalRule {
  readonly matches: (input: TraitSignalInput) => boolean;
  readonly signals: Signals;
}

const STRONG = BP_SCALE;
const LIGHT = div(STRONG, 2);
const AFRAID = 5000;
const ANGRY = 7000;
const THREATENED = 6000;

const RULES: readonly SignalRule[] = [
  {
    matches: ({ label }) =>
      (label.act === "THREATEN" || label.act === "ACCUSE") && label.tone === "AGGRESSIVE",
    signals: { temper: STRONG, courage: LIGHT, empathy: -LIGHT },
  },
  {
    matches: ({ label }) => label.act === "TEASE" && label.tone === "PLAYFUL",
    signals: { humor: STRONG },
  },
  {
    matches: ({ label }) =>
      ((label.act === "PRAISE" || label.act === "TOUCH") && label.tone === "SEDUCTIVE") ||
      (label.act === "OFFER" && label.object === "DATE"),
    signals: { romanticBoldness: STRONG },
  },
  {
    matches: ({ label }) => label.act === "APOLOGIZE",
    signals: { pride: -STRONG, empathy: LIGHT },
  },
  {
    matches: ({ label }) => label.act === "REFUSE" && label.tone === "AGGRESSIVE",
    signals: { pride: LIGHT, temper: LIGHT },
  },
  { matches: ({ label }) => label.isFalse, signals: { honesty: -STRONG } },
  {
    matches: ({ revealsAnotherSecret }) => revealsAnotherSecret,
    signals: { honesty: -LIGHT, empathy: -LIGHT },
  },
  {
    matches: ({ label, owesAnswer, fear }) =>
      (label.act === "STAY_SILENT" && owesAnswer) || (label.act === "WITHDRAW" && fear >= AFRAID),
    signals: { sociability: -LIGHT, courage: -LIGHT },
  },
  {
    matches: ({ label }) =>
      (label.act === "GREET" || label.act === "CHAT") && label.tone === "WARM",
    signals: { sociability: LIGHT, empathy: LIGHT },
  },
  {
    matches: ({ label }) => label.act === "OFFER" && label.object === "HELP",
    signals: { empathy: STRONG },
  },
  { matches: ({ interrupts }) => interrupts, signals: { selfControl: -LIGHT } },
  {
    matches: ({ label, anger, response }) =>
      label.tone !== "AGGRESSIVE" &&
      anger >= ANGRY &&
      response !== null &&
      response.given >= 0 &&
      response.received <= -2,
    signals: { selfControl: STRONG },
  },
  {
    matches: ({ label, threat }) =>
      (label.act === "FAREWELL" || label.act === "LEAVE") && threat >= THREATENED,
    signals: { courage: -STRONG },
  },
];

/** The sum of all matching signals for a trait, limited to its bipolar scale. */
export function traitSignals(input: TraitSignalInput): Signals {
  const result: Signals = {};
  for (const { matches, signals } of RULES) {
    if (!matches(input)) {
      continue;
    }
    // Only keys of this statically typed rule table enter the sum.
    for (const trait of Object.keys(signals) as TraitId[]) {
      result[trait] = (result[trait] ?? 0) + (signals[trait] ?? 0);
    }
  }
  for (const trait of Object.keys(result) as TraitId[]) {
    result[trait] = toBipolarBp(result[trait] ?? 0);
  }
  return result;
}
