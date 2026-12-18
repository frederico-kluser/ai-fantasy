/**
 * The events of a step (overview §3.2, simulation-model §16 step 8): what
 * happened, in the order it happened, for the site, the inspector, the session
 * log and the staging package (AI-03). Events hold ids, catalog ids and
 * integers only: no free text, like the state (invariant 3).
 */
import type { StateDelta } from "../acts/deltas.ts";
import type { ActLabel, OutcomeBand } from "../acts/label.ts";
import type { ActPerspective } from "../acts/perspectives.ts";
import type { Attention } from "../acts/attention.ts";
import type { CharacterState } from "../character/state.ts";
import type { Bp } from "../domain/bp.ts";
import { compareIds, type CharacterId, type FactId } from "../domain/ids.ts";
import { hasFactDetails, type Perspective } from "../memory/copy.ts";
import type { Fact } from "../memory/fact.ts";
import type { ToneId } from "../presets/tones.ts";
import type { SignalPerceived } from "../signals/perceive.ts";
import type { SliceEnd } from "../turns/end.ts";

export type { SignalPerceived } from "../signals/perceive.ts";

/** Who perceived an act, how, and the tone a `DIRECT` listener read (`null` for the others). */
export interface ActListener {
  readonly id: CharacterId;
  readonly perspective: ActPerspective;
  readonly tone: ToneId | null;
  readonly attention?: Attention;
}

/** An act was resolved (simulation-model §16 step 5): the real act, whatever the listeners read. */
export interface ActResolved {
  readonly kind: "ActResolved";
  /** The tick of the decision point. */
  readonly tick: number;
  /** The fact the act became. */
  readonly fact: FactId;
  readonly author: CharacterId;
  readonly label: ActLabel;
  /** The outcome band of a request this act answers (dialogue-acts §8.2), or `null`. */
  readonly band: OutcomeBand | null;
  /** The cost of the act in ticks. */
  readonly ticks: number;
  /** A third party acted over an obligation of the last act (simulation-model §11 item 4). */
  readonly interruption: boolean;
  /** Who perceived it, by id. */
  readonly listeners: readonly ActListener[];
}

/**
 * The changes an act or an ignored obligation made to one character
 * (simulation-model §9 and §10): the deltas of its appraisal, finished.
 */
export interface StatusChanged {
  readonly kind: "StatusChanged";
  readonly tick: number;
  readonly character: CharacterId;
  /** The fact of the act, or of the obligation ignored, that caused the changes. */
  readonly fact: FactId;
  readonly cause: "ACT" | "IGNORED";
  readonly deltas: readonly StateDelta[];
}

/** Nobody acted at a decision point: a tick of silence (simulation-model §11 item 3). */
export interface Silence {
  readonly kind: "Silence";
  readonly tick: number;
  /** Ticks of silence in a row, this one included. */
  readonly silentTicks: number;
}

/** Someone who was leaving reached an exit and left the slice (simulation-model §16 step 6.7). */
export interface CharacterLeft {
  readonly kind: "CharacterLeft";
  readonly tick: number;
  readonly character: CharacterId;
  /** The exit cell. */
  readonly cell: number;
}

/** The slice ended (simulation-model §11 item 6). */
export interface SceneEnded {
  readonly kind: "SceneEnded";
  readonly tick: number;
  readonly reason: SliceEnd;
}

/** A fact the speaker knows, as its copy keeps it. */
export interface KnownFactView {
  readonly fact: FactId;
  readonly perspective: Perspective;
  readonly fidelity: Bp;
  /** The offenders in the speaker's version (the false one of a lie it believed). */
  readonly offenders: readonly CharacterId[];
}

/**
 * A speech act to stage (simulation-model §16 step 8, ai-integration §5.1):
 * the symbolic data the staging package turns into words. The text model only
 * stages it; nothing it returns comes back to the state.
 */
export interface RenderRequested {
  readonly kind: "RenderRequested";
  readonly tick: number;
  readonly fact: FactId;
  readonly speaker: CharacterId;
  readonly label: ActLabel;
  readonly band: OutcomeBand | null;
  /** Who perceived the act and how, by id; the `DIRECT` ones are the audience. */
  readonly listeners: readonly { readonly id: CharacterId; readonly perspective: ActPerspective }[];
  /** Up to 12 facts the speaker holds a copy of (see {@link knownFactsOf}). */
  readonly knownFacts: readonly KnownFactView[];
}

/** An event of a step. */
export type EngineEvent =
  | ActResolved
  | SignalPerceived
  | StatusChanged
  | Silence
  | CharacterLeft
  | SceneEnded
  | RenderRequested;

/** The kinds of event, in the order of simulation-model §16 step 8. */
export const EVENT_KINDS = [
  "ActResolved",
  "SignalPerceived",
  "StatusChanged",
  "Silence",
  "CharacterLeft",
  "SceneEnded",
  "RenderRequested",
] as const satisfies readonly EngineEvent["kind"][];

/** Facts of a render request at most: those of the staging package (ai-integration §5.1). */
export const RENDER_FACTS_MAX = 12;

/**
 * Up to 12 detailed copies older than the act being staged. The referenced fact
 * takes one slot when known. Remaining slots favor importance and recency.
 */
export function knownFactsOf(
  speaker: CharacterState,
  facts: readonly Fact[],
  except: FactId,
  referenced?: FactId,
): KnownFactView[] {
  return speaker.memories
    .filter((copy) => copy.fact < except && hasFactDetails(copy))
    .sort(
      (a, b) =>
        Number(b.fact === referenced) - Number(a.fact === referenced) ||
        b.importance - a.importance ||
        b.fact - a.fact,
    )
    .slice(0, RENDER_FACTS_MAX)
    .sort((a, b) => a.fact - b.fact)
    .map((copy) => {
      const fact = facts.find((held) => held.id === copy.fact);
      return {
        fact: copy.fact,
        perspective: copy.perspective,
        fidelity: copy.fidelity,
        offenders: copy.falseOffenders ?? fact?.offenders ?? [],
      };
    });
}

/**
 * One `StatusChanged` per character with deltas, in increasing id order, each
 * with its own deltas in the order given.
 */
export function statusChanges(
  base: Pick<StatusChanged, "tick" | "fact" | "cause">,
  deltas: readonly StateDelta[],
): StatusChanged[] {
  const who = [...new Set(deltas.map((delta) => delta.who))].sort(compareIds);
  return who.map((character) => ({
    kind: "StatusChanged",
    ...base,
    character,
    deltas: deltas.filter((delta) => delta.who === character),
  }));
}
