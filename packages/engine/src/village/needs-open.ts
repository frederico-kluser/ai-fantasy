/** Bring the household records to the same starting point for VID-02. */
import { div } from "../domain/math.ts";
import { err, ok } from "../domain/result.ts";
import { hashState } from "../session/hash.ts";
import { SECONDS_PER_DAY } from "./calendar.ts";
import { checkVillageLifeState } from "./life-check.ts";
import { lifePositionOf } from "./life-state.ts";
import { validCharges } from "./needs-book.ts";
import { needsOpening, type NeedsOpening } from "./needs-schema.ts";
import type { NeedsResult, VillageNeedsContext, VillageNeedsState } from "./needs-types.ts";
import { readRoutineDay } from "./routine-check.ts";
import type { RoutineDayRequest } from "./routine-schema.ts";

/** Project the actual opening levels onto a LAR-06 window. */
export function needsWindow(
  state: Pick<VillageNeedsState, "resident" | "account" | "currency" | "life" | "levels">,
): RoutineDayRequest {
  return {
    formatVersion: 1,
    day: div(state.life.instant, SECONDS_PER_DAY),
    resident: state.resident,
    account: state.account,
    currency: state.currency,
    hunger: state.levels.hunger,
    fatigue: state.levels.fatigue,
    leisureCooldown: 0,
    offers: [],
  };
}

function matchesLife(ctx: VillageNeedsContext, input: NeedsOpening): boolean {
  const { life, foundation } = ctx;
  if (!checkVillageLifeState(life).ok || life.instant < ctx.ledger.instant) return false;
  if (hashState(life.calendar) !== hashState(foundation.calendar)) return false;
  if (lifePositionOf(life, input.resident) === null) return false;
  const identity = foundation.identities.residents[input.resident];
  const birth = life.residents[input.resident]?.birth;
  return identity?.bornAt === (birth?.certainty === "EXACT" ? birth.instant : null);
}

function distinctStock(ctx: VillageNeedsContext, input: NeedsOpening): boolean {
  const goods = ctx.ledger.resources.filter((row) => row.kind === "GOODS");
  return (
    input.food !== input.water &&
    goods.some((row) => row.resource === input.food) &&
    goods.some((row) => row.resource === input.water)
  );
}

/** Open one resident at their current VID-01 instant with validated stock and collection keys. */
export function createVillageNeeds(
  ctx: VillageNeedsContext,
  request: unknown,
): NeedsResult<VillageNeedsState> {
  const parsed = needsOpening.safeParse(request);
  if (!parsed.success) return err({ code: "INVALID_OPENING" });
  const input = parsed.data;
  if (!matchesLife(ctx, input)) return err({ code: "INVALID_LIFE" });
  const window = readRoutineDay(ctx, needsWindow({ ...input, life: ctx.life }));
  if (!window.ok) return window;
  if (!distinctStock(ctx, input)) return err({ code: "INVALID_STOCK" });
  if (!validCharges(ctx.ledger, input, ctx.life.instant)) return err({ code: "INVALID_CHARGE" });
  const charges = input.charges.sort((a, b) => a.at - b.at || a.operationId - b.operationId);
  return ok({
    ...input,
    charges,
    profile: 1,
    foundation: ctx.foundation,
    life: ctx.life,
    ledger: ctx.ledger,
    visits: ctx.visits,
    remainders: { fatigue: 0, hunger: 0, thirst: 0, hygiene: 0 },
    active: null,
    history: [],
  });
}
