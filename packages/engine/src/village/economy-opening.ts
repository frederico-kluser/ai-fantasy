/** Opening reconciliation against the three source registers (ECO-01). */
import { BP_SCALE } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import type { EconomyRegistry } from "./economy-schema.ts";
import type { EconomyContext, EconomyError, Failure, Inventory } from "./economy-types.ts";
import { checkVillageFoundation } from "./foundation-check.ts";
import { householdExists, placeExists, residentExists } from "./foundation-shared.ts";
import type { VillageFactId } from "./ids.ts";
import { checkVillageHousing } from "./housing-check.ts";
import { checkVillageLedger } from "./ledger-check.ts";
import type { LedgerBalance, LedgerHolder } from "./ledger-types.ts";
import type { AccountId, ResourceId } from "./transaction-types.ts";

/** Identities and housing facts already in use before the economic journal opens. */
export function occupiedFacts(ctx: EconomyContext): Set<VillageFactId> {
  const { residents, households, places } = ctx.foundation.identities;
  return new Set([
    ...residents.map((row) => row.createdBy),
    ...households.map((row) => row.createdBy),
    ...places.map((row) => row.createdBy),
    ...ctx.housing.transitions.map((row) => row.fact),
    ...ctx.housing.notices.map((row) => row.fact),
  ]);
}

function validSources({ foundation, housing, ledger }: EconomyContext): boolean {
  if (!checkVillageFoundation(foundation).ok || !checkVillageHousing(foundation, housing).ok)
    return false;
  if (ledger.instant !== 0 || !checkVillageLedger(ledger).ok) return false;
  if (ledger.entries.some((entry) => entry.kind !== "OPENING")) return false;
  if (canonicalize(foundation.calendar) !== canonicalize(ledger.calendar)) return false;
  return ledger.accounts.every(({ holder }) =>
    holder.kind === "RESIDENT"
      ? residentExists(foundation, holder.resident)
      : householdExists(foundation, holder.household),
  );
}

export function owner(state: Inventory, account: AccountId): LedgerHolder | undefined {
  return state.ledger.accounts.find((row) => row.account === account)?.holder;
}

function validCatalog(state: Inventory, book: EconomyRegistry): boolean {
  const goods = state.ledger.resources.filter((row) => row.kind === "GOODS");
  const resources = new Set(book.catalog.map((row) => row.resource));
  return goods.length === book.catalog.length && goods.every((row) => resources.has(row.resource));
}

function validAsset(state: Inventory, asset: EconomyRegistry["buildings"][number]): boolean {
  return (
    residentExists(state.foundation, asset.author) && placeExists(state.foundation, asset.place)
  );
}

function openLots(state: Inventory, book: EconomyRegistry): Failure {
  for (const lot of book.lots) {
    if (state.lots.has(lot.id)) return "DUPLICATE_ASSET";
    const holder = owner(state, lot.account);
    const unit = book.catalog.find((row) => row.resource === lot.resource)?.unit;
    if (!validAsset(state, lot) || !holder || !unit) return "UNKNOWN_REFERENCE";
    const origins = [{ root: lot.id, amount: lot.amount }];
    state.lots.set(lot.id, { ...lot, holder, unit, origins });
    state.availableFrom.set(lot.id, state.ledger.instant);
  }
  return null;
}

function openTools(state: Inventory, book: EconomyRegistry): Failure {
  for (const row of book.tools) {
    if (state.tools.has(row.id)) return "DUPLICATE_ASSET";
    if (
      !validAsset(state, row) ||
      !residentExists(state.foundation, row.custodian) ||
      !residentExists(state.foundation, row.holder)
    )
      return "UNKNOWN_REFERENCE";
    const { holder, ...tool } = row;
    state.tools.set(row.id, { ...tool, shares: [{ holder, amount: BP_SCALE }], use: null });
  }
  return null;
}

function checkBuildings(state: Inventory, book: EconomyRegistry): Failure {
  const places = new Set(book.buildings.map((row) => row.place));
  if (places.size !== book.buildings.length) return "DUPLICATE_ASSET";
  for (const building of book.buildings) {
    const place = state.foundation.places.find((row) => row.id === building.place);
    if (!validAsset(state, building) || !place || place.kind === "SQUARE")
      return "UNKNOWN_REFERENCE";
  }
  return null;
}

function key(account: AccountId, resource: ResourceId): string {
  return `${account}/${resource}`;
}

function physicalBalances(state: Pick<Inventory, "ledger">): readonly LedgerBalance[] {
  const physical = new Set(
    state.ledger.resources.filter((row) => row.kind === "GOODS").map((row) => row.resource),
  );
  return state.ledger.balances.filter((row) => physical.has(row.resource));
}

/** Debit each physical balance once per lot. All pairs must end at zero. */
export function reconciled(state: Pick<Inventory, "ledger" | "lots">): boolean {
  const remaining = new Map(
    physicalBalances(state).map((row) => [key(row.account, row.resource), row.amount]),
  );
  for (const lot of state.lots.values()) {
    const pair = key(lot.account, lot.resource);
    const rest = (remaining.get(pair) ?? 0) - lot.amount;
    if (rest < 0) return false;
    if (rest === 0) remaining.delete(pair);
    else remaining.set(pair, rest);
  }
  return remaining.size === 0;
}

/** Builds a private draft with original roots and an unpartitioned title per tool. */
export function openInventory(
  ctx: EconomyContext,
  book: EconomyRegistry,
): Result<Inventory, EconomyError> {
  if (!validSources(ctx)) return err({ code: "INVALID_CONTEXT" });
  const state: Inventory = {
    foundation: ctx.foundation,
    ledger: ctx.ledger,
    lots: new Map(),
    availableFrom: new Map(),
    losses: [],
    tools: new Map(),
    repairEnds: new Map(),
    toolBusyUntil: new Map(),
    grants: new Map(),
  };
  if (!validCatalog(state, book)) return err({ code: "INVALID_CATALOG" });
  const code = openLots(state, book) ?? openTools(state, book) ?? checkBuildings(state, book);
  if (code) return err({ code });
  if (!reconciled(state)) return err({ code: "STOCK_MISMATCH" });
  return ok(state);
}
