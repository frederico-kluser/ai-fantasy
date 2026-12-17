/** Presentation and billing recovered from a checked position in a session. */
import { MAX_FALA_LENGTH, type EarlierLine } from "@ai-fantasy/ai";
import {
  toCharacterId,
  toFactId,
  type CharacterIdentity,
  type SessionLog,
} from "@ai-fantasy/engine";
import { z } from "zod";

import type { ScenePresentation } from "../../engine/session-protocol.ts";

const chargeSchema = z.object({ costUsd: z.number().nonnegative().nullish() });
const textChargeSchema = chargeSchema.extend({
  kind: z.literal("TEXT_RENDER"),
  budgetExceeded: z.boolean(),
});
const playerChargeSchema = z.object({
  kind: z.literal("PLAYER_LINE_READ"),
  record: chargeSchema.nullable(),
});

function chargeOf(role: string, call: unknown) {
  if (role === "textModel") {
    return textChargeSchema.safeParse(call).data;
  }
  const read = playerChargeSchema.safeParse(call).data;
  return {
    costUsd: read === undefined ? chargeSchema.safeParse(call).data?.costUsd : read.record?.costUsd,
    budgetExceeded: false,
  };
}

/** Keeps the same billing total and notice when a live session resumes. */
export function stagingBudget(log: SessionLog, through: number) {
  let spentUsd = 0;
  let budgetExceeded = false;
  for (const entry of log.entries) {
    if (entry.kind === "ai" && entry.step <= through) {
      const charge = chargeOf(entry.role, entry.call);
      spentUsd = Math.min(spentUsd + (charge?.costUsd ?? 0), Number.MAX_VALUE);
      budgetExceeded ||= charge?.budgetExceeded === true;
    }
  }
  return { spentUsd, budgetExceeded };
}

/** Reads identities separately from engine state, including older name-only snapshots. */
export function stagingIdentities(cast: ScenePresentation["cast"]): CharacterIdentity[] {
  return cast.flatMap(({ id, name, ...profile }) => {
    const checked = toCharacterId(id);
    return checked.ok
      ? [
          {
            id: checked.value,
            name,
            pronouns: profile.pronouns ?? "",
            description: profile.description ?? "",
            role: profile.role ?? "",
            archetype: profile.archetype ?? null,
            ageBand: profile.ageBand ?? "ADULT",
            speechRegister: profile.speechRegister ?? "COLLOQUIAL",
          },
        ]
      : [];
  });
}

/**
 * Keeps context lines within the same length limit as a generated utterance.
 * The original remains in the transcript and in the log.
 */
export function shortSpeech(line: string): string {
  return Array.from(line).slice(0, MAX_FALA_LENGTH).join("");
}

/** Restores the lines the new pending presentation can draw on. */
export function stagingLines(transcript: ScenePresentation["transcript"]): EarlierLine[] {
  return transcript.flatMap(({ id, speaker, fala, gesto }) => {
    if (!id.startsWith("act-") || speaker === null) {
      return [];
    }
    const fact = toFactId(Number(id.slice(4)));
    return fact.ok ? [{ fact: fact.value, name: speaker, fala: shortSpeech(fala), gesto }] : [];
  });
}
