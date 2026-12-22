/** Chronological settlement of one personal interval (VID-02, ADR 0053). */
import { err, ok } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { applyOnce, collect } from "./needs-book.ts";
import { nextNeedsWake, stepNeeds } from "./needs-clock.ts";
import type {
  ActiveNeedsInterval,
  NeedsResult,
  NeedsWake,
  VillageNeedsState,
} from "./needs-types.ts";
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";
import { planStay } from "./visits-plan.ts";
import type { VillageVisits } from "./visits-types.ts";

function actualVisits(
  state: VillageNeedsState,
  active: ActiveNeedsInterval,
): NeedsResult<VillageVisits> {
  if (active.stay === null) return ok(state.visits);
  const stay = planStay(state.foundation, state.visits, {
    ...active.stay,
    until: state.life.instant,
  });
  return stay.ok ? ok(stay.value.visits) : stay;
}

function close(
  state: VillageNeedsState,
  active: ActiveNeedsInterval,
  wake: NeedsWake,
): NeedsResult<VillageNeedsState> {
  const visits = actualVisits(state, active);
  if (!visits.ok) return visits;
  const paid =
    wake.completed && active.wage !== null
      ? applyOnce(state.ledger, wake.at, active.wage)
      : ok(state.ledger);
  if (!paid.ok) return paid;
  const { from, eventId, activity, consumption } = active;
  const { urgent, alarm, completed } = wake;
  const row = {
    from,
    until: wake.at,
    eventId,
    activity,
    consumption,
    urgent,
    alarm,
    completed,
    ...(wake.restriction === undefined ? {} : { restriction: wake.restriction }),
  };
  return ok({
    ...state,
    ledger: paid.value,
    visits: visits.value,
    active: null,
    history: [...state.history, row],
  });
}

function settle(state: VillageNeedsState, wake: NeedsWake): NeedsResult<VillageNeedsState> {
  const active = state.active;
  if (active === null) return err({ code: "INVALID_ACTIVITY" });
  const stop =
    wake.completed || wake.alarm || wake.urgent.length > 0 || wake.restriction !== undefined;
  const current = stop ? close(state, active, wake) : ok(state);
  if (!current.ok || !wake.charge) return current;
  return collect(current.value);
}

function resolveWake(state: VillageNeedsState, wake: NeedsWake): NeedsResult<VillageNeedsState> {
  const step = stepNeeds(state, wake.at);
  return step.ok ? settle(step.value, wake) : step;
}

function validTarget(now: Instant, target: number): target is Instant {
  return Number.isSafeInteger(target) && target >= now && target <= TRANSACTION_INT_MAX;
}

/**
 * Advance until the requested cut or the first stop that needs a fresh choice.
 * Each nonterminal wake consumes at least one charge. A stopped clock never
 * spends the remainder of the requested interval on an implicit activity.
 */
export function advanceVillageNeeds(
  state: VillageNeedsState,
  target: number,
  options: { readonly paused?: boolean } = {},
): NeedsResult<VillageNeedsState> {
  if (!validTarget(state.life.instant, target)) {
    return err({ code: "INVALID_INSTANT" });
  }
  if (options.paused === true) return ok(state);
  let current = state;
  while (current.life.instant < target) {
    const wake = nextNeedsWake(current);
    if (wake === null) break;
    if (wake.at > target) return stepNeeds(current, target);
    const resolved = resolveWake(current, wake);
    if (!resolved.ok) return resolved;
    current = resolved.value;
  }
  return ok(current);
}
