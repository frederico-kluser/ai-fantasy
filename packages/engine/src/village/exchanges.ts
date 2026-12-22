/** Structured speech without narration (DIL-01, ADR 0076). */
import { err, ok } from "../domain/result.ts";
import { checkVillageArchive } from "./archive-check.ts";
import { checkEncounter } from "./encounter.ts";
import type { EncounterDecided, EncounterState } from "./encounter-types.ts";
import { intention, ownIntent, spoken } from "./exchange-content.ts";
import { readings } from "./exchange-receipts.ts";
import {
  exchangeSchema,
  reading,
  type ExchangeResult,
  type Supplement,
  type VillageExchange,
  type VillageExchangeContext,
  type VillageExchangeView,
} from "./exchange-schema.ts";

export type {
  ExchangeContent,
  ExchangeError,
  ExchangeInterpretation,
  ExchangeReceipt,
  VillageExchange,
  VillageExchangeContext,
  VillageExchangeRequest,
  VillageExchangeView,
} from "./exchange-schema.ts";
export {
  proveVillageLoan,
  type VillageLoanEvidence,
  type VillageDisbursement,
} from "./exchange-loan.ts";

function fresh(state: EncounterState, supplement: Supplement): EncounterDecided | null {
  if (!checkEncounter(state).ok || !checkVillageArchive(state.archive).ok) return null;
  const cmd = state.decided;
  if (!cmd || cmd.at !== state.instant || cmd.executedTicks !== 0) return null;
  if (state.pending.ticks !== cmd.ticks || state.scene.awaiting !== null) return null;
  if (
    state.projection.meetingId !== supplement.meeting ||
    cmd.archiveFact !== supplement.archiveFact
  )
    return null;
  return cmd;
}

/** Bind one validated supplement to an emission. Only the coordinator retains this record. */
export function recordVillageExchange(
  ctx: VillageExchangeContext,
  raw: unknown,
): ExchangeResult<VillageExchange> {
  const parsed = exchangeSchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_EXCHANGE" });
  const { decision } = ctx;
  const { projection } = decision.encounter;
  const input = parsed.data;
  const cmd = fresh(decision.encounter, input);
  if (!cmd) return err({ code: "INVALID_EMISSION" });
  const content = spoken(projection, cmd, input);
  if (!content) return err({ code: "INVALID_EXCHANGE" });
  if (!ownIntent(ctx, cmd, input)) return err({ code: "INVALID_INTENT" });
  const signed = input.signed ?? false;
  const people = readings(decision, cmd, signed);
  if (!people) return err({ code: "INVALID_EMISSION" });
  return ok({
    formatVersion: 1,
    meeting: projection.meetingId,
    archiveFact: cmd.archiveFact,
    at: cmd.at,
    author: cmd.resident,
    targets: content.targets,
    intention: { id: 1, value: intention(input.intention) },
    content: { id: 2, value: content.value },
    omission: { id: 3, value: input.omission ?? null },
    emission: { id: 4, legacyFact: cmd.fact, intention: 1, content: 2, omission: 3, signed },
    ...people,
  });
}

/** Read one recipient's view at a cut. Missing and future receipts are indistinguishable. */
export function readVillageExchange(
  exchange: VillageExchange,
  raw: unknown,
): ExchangeResult<VillageExchangeView | null> {
  const parsed = reading.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_VIEW" });
  const { resident, at } = parsed.data;
  const row = exchange.receipts.find((item) => item.resident === resident);
  if (!row || row.at > at) return ok(null);
  const local = exchange.interpretations.find((item) => item.receipt === row.id);
  if (!local) return err({ code: "INVALID_VIEW" });
  const { author, targets } = exchange;
  const { perspective } = row;
  const complete = perspective === "DIRECT" || perspective === "SILENCE";
  const content = complete && local.content === 2 ? exchange.content.value : null;
  return ok({
    at: row.at,
    author,
    targets,
    perspective,
    signature: local.signature,
    content,
    tone: complete ? local.tone : null,
  });
}
