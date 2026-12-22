/** Project the batch against one person's PSI-01 copies at the authorized cut. */
import { div, mulBp } from "../domain/math.ts";
import type { EmotionId } from "../presets/emotions.ts";
import {
  batchSchema,
  REACTIONS,
  type EmotionCause,
  type VillageAppraisalBatch,
} from "./emotion-profile.ts";
import { villageEpisodeAt, type VillageEpisodeHistory } from "./episodes.ts";
import type { VillageNeedsState } from "./needs-types.ts";

/** One resolved causal input, stripped of public ids and unrelated memory details. */
export interface Impact {
  readonly cause: EmotionCause;
  readonly emotion: EmotionId;
  readonly delta: number;
  readonly pressure: number;
  readonly shift: number;
}

interface Appraisal {
  readonly alias: number;
  readonly signal: keyof typeof REACTIONS;
  readonly baselineShift: number;
}

function impact(history: VillageEpisodeHistory, row: Appraisal): Impact | null {
  const { alias, signal, baselineShift } = row;
  const copy = villageEpisodeAt(history, alias);
  if (copy?.kind !== "MEMORY" || copy.receivedAt !== history.cut || copy.details.length === 0)
    return null;
  const force = mulBp(copy.importance, copy.fidelity);
  const [emotion, direction, pressure] = REACTIONS[signal];
  return {
    cause: { alias, signal, person: copy.reportedBy },
    emotion,
    delta: direction * force + 0,
    pressure: pressure * div(force, 2) + 0,
    shift: baselineShift,
  };
}

/** A receipt can supply at most one signal in the sole batch for that second. */
export function impactsAt(body: VillageNeedsState, batch: VillageAppraisalBatch): Impact[] | null {
  const parsed = batchSchema.safeParse(batch.document);
  if (!parsed.success) return null;
  const { at, resident, appraisals } = parsed.data;
  if (at !== body.life.instant || resident !== body.resident) return null;
  const history = batch.episodes.read({ observer: { kind: "RESIDENT", resident }, at });
  if (!history.ok) return null;
  const impacts: Impact[] = [];
  for (const row of appraisals.toSorted((a, b) => a.alias - b.alias)) {
    if (impacts.at(-1)?.cause.alias === row.alias) return null;
    const change = impact(history.value, row);
    if (change === null) return null;
    impacts.push(change);
  }
  return impacts;
}
