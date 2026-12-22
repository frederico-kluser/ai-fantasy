/** Local information, representation of an account and one exposure per participant. */
import { BP_SCALE } from "../domain/math.ts";
import type { EconomyLot } from "./economy-types.ts";
import { canEnterPlace, knowsPlaceOffer } from "./foundation-query.ts";
import type { VillageFoundation } from "./foundation-types.ts";
import type { ResidentId, VillagePlaceId } from "./ids.ts";
import type { LedgerHolder } from "./ledger-types.ts";
import type { Desk, MarketRefusal, Proposal } from "./market-profile.ts";
import type { AccountId } from "./transaction-types.ts";

interface Candidate {
  readonly order: Proposal;
  readonly owner: string;
}

export function localAccess(
  foundation: VillageFoundation,
  place: VillagePlaceId,
  agent: ResidentId,
): boolean {
  if (!canEnterPlace(foundation, agent, place)) return false;
  return (
    knowsPlaceOffer(foundation, agent, place, "MEET") ||
    knowsPlaceOffer(foundation, agent, place, "WORK")
  );
}

export function ownerOf(desk: Desk, account: AccountId): LedgerHolder | undefined {
  return desk.ledger.accounts.find((row) => row.account === account)?.holder;
}

function represents(foundation: VillageFoundation, owner: LedgerHolder, agent: ResidentId) {
  if (owner.kind === "RESIDENT") return owner.resident === agent;
  return foundation.residences.some(
    (row) => row.resident === agent && row.household === owner.household,
  );
}

function freshAt(lot: EconomyLot, at: number): boolean {
  if (lot.quality !== BP_SCALE || lot.condition !== BP_SCALE) return false;
  return lot.until === null || at < lot.until;
}

function eligibleLot(desk: Desk, order: Proposal): boolean {
  if (order.side === "BUY") return true;
  const lot = desk.lots.get(order.lot);
  const { place, grain, lotKg, at } = desk.book;
  if (!lot || lot.account !== order.account || lot.place !== place) return false;
  if (lot.resource !== grain || lot.unit !== "KILOGRAM" || lot.amount !== lotKg) return false;
  return freshAt(lot, at);
}

function applicant(
  desk: Desk,
  foundation: VillageFoundation,
  order: Proposal,
): Candidate | MarketRefusal["reason"] {
  const { submittedAt, agent } = order;
  const { opensAt, at, place } = desk.book;
  if (submittedAt < opensAt || submittedAt >= at) return "OUTSIDE_WINDOW";
  if (!localAccess(foundation, place, agent)) return "NOT_LOCAL";
  const holder = ownerOf(desk, order.account);
  if (!holder) return "UNKNOWN_ACCOUNT";
  if (!represents(foundation, holder, agent)) return "NO_AUTHORITY";
  if (!eligibleLot(desk, order)) return "INVALID_LOT";
  const owner = holder.kind === "RESIDENT" ? "R" + holder.resident : "H" + holder.household;
  return { order, owner };
}

function repeated<T>(values: readonly T[]) {
  const seen = new Set<T>();
  const duplicates = new Set<T>();
  for (const value of values) {
    if (seen.has(value)) duplicates.add(value);
    seen.add(value);
  }
  return duplicates;
}

/** Check authority first so a forged order cannot disqualify someone else's legitimate offer. */
export function applicants(desk: Desk, foundation: VillageFoundation): Proposal[] {
  const candidates: Candidate[] = [];
  for (const order of desk.book.orders) {
    const entry = applicant(desk, foundation, order);
    if (typeof entry === "string") desk.refused.push({ order: order.id, reason: entry });
    else candidates.push(entry);
  }
  const agents = repeated(candidates.map((entry) => entry.order.agent));
  const owners = repeated(candidates.map((entry) => entry.owner));
  const allowed = [];
  for (const { order, owner } of candidates) {
    if (agents.has(order.agent) || owners.has(owner)) {
      desk.refused.push({ order: order.id, reason: "DUPLICATE_PARTICIPANT" });
    } else allowed.push(order);
  }
  return allowed;
}
