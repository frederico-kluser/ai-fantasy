/** Historical projection of the village property registry (ECO-01, ADR 0054). */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { authorizeLot, debitLot, deliverLot, mergeLots, splitLot } from "./economy-lots.ts";
import { openInventory, reconciled } from "./economy-opening.ts";
import {
  economySchema,
  type EconomyEvent,
  type EconomyRegistry,
  type EventOf,
} from "./economy-schema.ts";
import { assignShares, authorizeShares, grantUse, repairTool } from "./economy-tools.ts";
import type {
  EconomyBuilding,
  EconomyContext,
  EconomyError,
  Failure,
  Inventory,
  VillageEconomy,
} from "./economy-types.ts";
import { rightsAt } from "./housing-query.ts";
import type { VillageFactId } from "./ids.ts";
import { isLedgerInt } from "./ledger-shared.ts";

export {
  ECONOMY_FORMAT_VERSION,
  type EconomyEvent,
  type EconomyRegistry,
} from "./economy-schema.ts";
export type {
  EconomyBuilding,
  EconomyContext,
  EconomyError,
  EconomyLoss,
  EconomyLot,
  EconomyTool,
  LotPortion,
  VillageEconomy,
} from "./economy-types.ts";

function settle(state: Inventory, event: EventOf<"SETTLE">): Failure {
  const permit = state.grants.get(event.authorization);
  if (!permit) return "INVALID_AUTHORIZATION";
  state.grants.delete(event.authorization);
  const { grant } = permit;
  return grant.kind === "AUTHORIZE_SHARE"
    ? assignShares(state, grant)
    : deliverLot(state, grant, permit.lot, event.at);
}

function apply(state: Inventory, event: EconomyEvent): Failure {
  switch (event.kind) {
    case "SPLIT":
      return splitLot(state, event);
    case "MERGE":
      return mergeLots(state, event);
    case "LOSS":
      return debitLot(state, event);
    case "AUTHORIZE_LOT":
      return authorizeLot(state, event);
    case "AUTHORIZE_SHARE":
      return authorizeShares(state, event);
    case "SETTLE":
      return settle(state, event);
    case "GRANT_USE":
      return grantUse(state, event);
    case "REPAIR":
      return repairTool(state, event);
  }
}

function occupiedFacts(ctx: EconomyContext): Set<VillageFactId> {
  const { residents, households, places } = ctx.foundation.identities;
  return new Set([
    ...residents.map((row) => row.createdBy),
    ...households.map((row) => row.createdBy),
    ...places.map((row) => row.createdBy),
    ...ctx.housing.transitions.map((row) => row.fact),
    ...ctx.housing.notices.map((row) => row.fact),
  ]);
}

function replay(
  state: Inventory,
  events: readonly EconomyEvent[],
  facts: Set<VillageFactId>,
): EconomyError | null {
  for (const event of events) {
    const { fact } = event;
    if (facts.has(fact)) return { code: "DUPLICATE_FACT", fact };
    facts.add(fact);
    const code = apply(state, event);
    if (code) return { code, fact };
    if (!reconciled(state)) return { code: "STOCK_MISMATCH", fact };
  }
  return null;
}

function buildingsAt(ctx: EconomyContext, book: EconomyRegistry, at: Instant): EconomyBuilding[] {
  const rights = rightsAt(ctx.housing, at);
  return book.buildings
    .sort((a, b) => a.place - b.place)
    .map((building) => ({
      ...building,
      rights: rights
        .filter((row) => row.place === building.place)
        .map(({ id, kind, holder, scope, from, until }) => ({
          id,
          kind,
          holder,
          scope,
          from,
          until,
        })),
    }));
}

/**
 * Project physical lots, tools and building rights at the end of a second.
 * Reapply the effective prefix to the checked opening, leaving the sources intact.
 * Pass the final second to validate the whole journal.
 */
export function economyAt(
  ctx: EconomyContext,
  raw: unknown,
  at: Instant,
): Result<VillageEconomy, EconomyError> {
  if (!isLedgerInt(at)) return err({ code: "INVALID_INSTANT" });
  const parsed = economySchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_REGISTRY" });
  const book = parsed.data;
  const opened = openInventory(ctx, book);
  if (!opened.ok) return opened;
  const state = opened.value;
  const events = book.events
    .filter((row) => row.at <= at)
    .sort((a, b) => a.at - b.at || a.fact - b.fact);
  const failure = replay(state, events, occupiedFacts(ctx));
  if (failure) return err(failure);
  const tools = [...state.tools.values()].sort((a, b) => a.id - b.id);
  return ok({
    formatVersion: book.formatVersion,
    at,
    catalog: book.catalog.sort((a, b) => a.resource - b.resource),
    events,
    ledger: state.ledger,
    lots: [...state.lots.values()].sort((a, b) => a.id - b.id),
    losses: state.losses,
    tools: tools.map((tool) => (tool.use && tool.use.until <= at ? { ...tool, use: null } : tool)),
    buildings: buildingsAt(ctx, book, at),
  });
}
