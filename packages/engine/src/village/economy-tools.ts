/** A single tool retains its maker, custody and identity through assignments and repair. */
import { debitLot } from "./economy-lots.ts";
import type { EventOf } from "./economy-schema.ts";
import type { EconomyTool, Failure, Inventory } from "./economy-types.ts";
import { canEnterPlace } from "./foundation-query.ts";
import { residentExists } from "./foundation-shared.ts";
import type { ResidentId } from "./ids.ts";
import type { LedgerHolder } from "./ledger-types.ts";

function shareOf(tool: EconomyTool, holder: ResidentId): number {
  return tool.shares.find((row) => row.holder === holder)?.amount ?? 0;
}

export function authorizeShares(state: Inventory, grant: EventOf<"AUTHORIZE_SHARE">): Failure {
  const tool = state.tools.get(grant.tool);
  if (!tool || !residentExists(state.foundation, grant.to)) return "UNKNOWN_REFERENCE";
  if (grant.from === grant.to) return "INVALID_AUTHORIZATION";
  if (shareOf(tool, grant.from) < grant.amount) return "INSUFFICIENT_SHARES";
  state.grants.set(grant.fact, { grant });
  return null;
}

export function assignShares(state: Inventory, grant: EventOf<"AUTHORIZE_SHARE">): Failure {
  const tool = state.tools.get(grant.tool);
  if (!tool) return "UNKNOWN_REFERENCE";
  const { from, to, amount } = grant;
  const rest = shareOf(tool, from) - amount;
  if (rest < 0) return "INSUFFICIENT_SHARES";
  const shares = tool.shares.filter((row) => row.holder !== from && row.holder !== to);
  if (rest > 0) shares.push({ holder: from, amount: rest });
  shares.push({ holder: to, amount: shareOf(tool, to) + amount });
  shares.sort((a, b) => a.holder - b.holder);
  state.tools.set(tool.id, { ...tool, shares });
  return null;
}

export function grantUse(state: Inventory, event: EventOf<"GRANT_USE">): Failure {
  const tool = state.tools.get(event.tool);
  if (!tool || !residentExists(state.foundation, event.to)) return "UNKNOWN_REFERENCE";
  if (event.by !== tool.custodian || event.by === event.to || event.at >= event.until)
    return "INVALID_USE";
  if ((state.toolBusyUntil.get(tool.id) ?? 0) > event.at) return "INVALID_USE";
  const use = { holder: event.to, from: event.at, until: event.until };
  state.toolBusyUntil.set(tool.id, use.until);
  state.tools.set(tool.id, { ...tool, use });
  return null;
}

function ownMaterial(state: Inventory, holder: LedgerHolder, by: ResidentId): boolean {
  if (holder.kind === "RESIDENT") return holder.resident === by;
  return state.foundation.residences.some(
    (row) => row.resident === by && row.household === holder.household,
  );
}

function usablePiece(state: Inventory, tool: EconomyTool, event: EventOf<"REPAIR">): boolean {
  const lot = state.lots.get(event.lot);
  if (!lot || lot.unit !== "PIECE" || lot.place !== tool.place || lot.condition === 0) return false;
  if (lot.until !== null && event.at >= lot.until) return false;
  if ((state.availableFrom.get(lot.id) ?? 0) > event.started) return false;
  return ownMaterial(state, lot.holder, event.by);
}

function freeInterval(state: Inventory, event: EventOf<"REPAIR">): boolean {
  return (
    event.started < event.at &&
    (state.toolBusyUntil.get(event.tool) ?? 0) <= event.started &&
    (state.repairEnds.get(event.by) ?? 0) <= event.started
  );
}

export function repairTool(state: Inventory, event: EventOf<"REPAIR">): Failure {
  const tool = state.tools.get(event.tool);
  if (!tool) return "UNKNOWN_REFERENCE";
  if (tool.custodian !== event.by || event.condition <= tool.condition) return "INVALID_REPAIR";
  if (!canEnterPlace(state.foundation, event.by, tool.place)) return "INVALID_REPAIR";
  if (!freeInterval(state, event) || !usablePiece(state, tool, event)) return "INVALID_REPAIR";
  const failure = debitLot(state, event);
  if (failure) return failure;
  state.repairEnds.set(event.by, event.at);
  state.toolBusyUntil.set(tool.id, event.at);
  state.tools.set(tool.id, { ...tool, condition: event.condition });
  return null;
}
