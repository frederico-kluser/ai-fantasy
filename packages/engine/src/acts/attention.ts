/** Selective attention uses interactions an observer personally heard. */
import { bondToward } from "../character/bonds.ts";
import type { CharacterState } from "../character/state.ts";
import type { CharacterId } from "../domain/ids.ts";
import type { ActFact, Fact } from "../memory/fact.ts";
import type { ActLabel } from "./label.ts";

const LOOKBACK_ACTS = 12;
const ATTENTION_TICKS = 24;

export interface AttentionContext {
  readonly tick: number;
  readonly sliceStart: number;
  readonly facts: readonly Fact[];
  readonly characters: readonly CharacterState[];
}

export type AttentionReason =
  "OPEN" | "ADDRESSED" | "LOUD" | "PARTNER" | "FAMILIAR" | "OTHER_PARTNER" | "PRIVATE";

export interface Attention {
  readonly reason: AttentionReason;
  readonly partner: CharacterId | null;
}

function exchangePartner(fact: ActFact, listener: CharacterState): CharacterId | null {
  const { targets } = fact.label;
  if (targets === "GROUP" || targets.length !== 1) return null;
  const target = targets[0] ?? null;
  if (fact.author === listener.id) return target;
  if (target !== listener.id) return null;
  return listener.memories.some((copy) => copy.fact === fact.id && copy.perspective === "DIRECT")
    ? fact.author
    : null;
}

function recentPartner(context: AttentionContext, listener: CharacterState): CharacterId | null {
  const recent = context.facts.slice(-LOOKBACK_ACTS).reverse();
  for (const fact of recent) {
    if (
      fact.kind !== "ACT" ||
      fact.id < context.sliceStart ||
      context.tick - fact.tick > ATTENTION_TICKS
    )
      continue;
    const partner = exchangePartner(fact, listener);
    if (partner !== null && context.characters.some(({ id }) => id === partner)) {
      return partner;
    }
  }
  return null;
}

function salientVoice(listener: CharacterState, speaker: CharacterId): boolean {
  const { axes } = bondToward(listener.bonds, speaker);
  return axes.affection >= 6000 || axes.fearOf >= 6000;
}

/** Describes attention after geometry determines that the listener could hear. */
export function attentionFor(
  context: AttentionContext,
  speaker: CharacterId,
  label: ActLabel,
  listener: CharacterState,
): Attention {
  const partner = recentPartner(context, listener);
  if (label.targets === "GROUP" || label.targets.includes(listener.id))
    return { reason: "ADDRESSED", partner };
  if (label.volume === "WHISPER") return { reason: "PRIVATE", partner };
  if (label.volume === "SHOUT") return { reason: "LOUD", partner };
  if (partner === null) return { reason: "OPEN", partner };
  if (speaker === partner) return { reason: "PARTNER", partner };
  return { reason: salientVoice(listener, speaker) ? "FAMILIAR" : "OTHER_PARTNER", partner };
}
