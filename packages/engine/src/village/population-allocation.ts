/** Resource-constrained allocation of households, ages, occupations and receipts. */
import { itemAt } from "../domain/lookup.ts";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { drawAddress, drawVillage, type DrawReceipt } from "./draws.ts";
import type { HouseholdId, ResidentId, VillagePlaceId } from "./ids.ts";
import type { Founder, PopulationRequest, PopulationError } from "./population-types.ts";

interface Book {
  readonly request: PopulationRequest;
  readonly draws: DrawReceipt[];
}

/** Adult seats exclude the reserved place of the assigned child, when present. */
export interface HouseholdPlan {
  readonly id: HouseholdId;
  readonly adults: ResidentId[];
  readonly child: ResidentId | null;
  readonly capacity: number;
}

/** Temporary allocation. Only the resulting records and receipts are published. */
export interface Allocation extends Book {
  readonly homes: HouseholdPlan[];
  readonly cash: number[];
  readonly people: Founder[];
  readonly days: number[];
  readonly workshops: VillagePlaceId[];
  readonly square: VillagePlaceId;
}

function sample(book: Book, cause: number, entity: number, bound: number): number | null {
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    purpose: 70,
    entity,
    instant: 0,
    cause,
    position: 0,
  });
  const result = drawVillage(book.request.key, address, { kind: "UNIFORM", bound });
  if (!result.ok) return null;
  book.draws.push(result.value.receipt);
  return result.value.outcome;
}

function homeAt(r: PopulationRequest, offset: number, index: number): HouseholdPlan {
  const rank = (index + offset) % r.households;
  const adults = [rank as ResidentId];
  const hasChild = rank < r.children;
  if (hasChild && r.parentsPerChild === 2) adults.push((r.households + rank) as ResidentId);
  return {
    id: index as HouseholdId,
    adults,
    child: hasChild ? ((r.population - r.children + rank) as ResidentId) : null,
    capacity: r.homeCapacity - Number(hasChild),
  };
}

function distribute(r: PopulationRequest, offset: number): HouseholdPlan[] {
  const homes = Array.from({ length: r.households }, (_, i) => homeAt(r, offset, i));
  let next = r.households + r.children * (r.parentsPerChild - 1);
  let cursor = 0;
  // Each step selects a home in stable round-robin order. The quotas guarantee space.
  while (next < r.population - r.children) {
    const home = itemAt(homes, cursor % homes.length);
    cursor += 1;
    if (home.adults.length === home.capacity) continue;
    home.adults.push(next as ResidentId);
    next += 1;
  }
  return homes;
}

function startingCash(book: Book): number[] | null {
  const { cashPerHome, cashSpread } = book.request.resources;
  const cash = Array.from({ length: book.request.households }, () => cashPerHome);
  for (let id = 0; id + 1 < cash.length; id += 2) {
    const offset = sample(book, 3, id, 2 * cashSpread + 1);
    if (offset === null) return null;
    cash[id] = cashPerHome + offset - cashSpread;
    cash[id + 1] = cashPerHome - offset + cashSpread;
  }
  return cash;
}

function employment(r: PopulationRequest, id: number, rotation: number): VillagePlaceId | null {
  const rank = (id + rotation) % (r.population - r.children);
  return rank < r.workers ? ((r.households + (rank % r.workshops)) as VillagePlaceId) : null;
}

function assign(
  plan: Allocation,
  home: HouseholdPlan,
  resident: ResidentId,
  rotation: number,
  parent: boolean,
): boolean {
  const r = plan.request;
  const child = resident === home.child;
  const range = child ? r.childAge : r.adultAge;
  const dependent = parent && home.child !== null ? itemAt(plan.days, home.child) + 18 * 365 : 0;
  const minimum = Math.max(dependent, range.min * 365);
  const extra = sample(plan, 4, resident, (range.max + 1) * 365 - minimum);
  const nameId = sample(plan, 5, resident, r.nameCount);
  if (extra === null || nameId === null) return false;
  const workplace = child ? null : employment(r, resident, rotation);
  const days = minimum + extra;
  plan.days[resident] = days;
  plan.people[resident] = {
    resident,
    household: home.id,
    home: Number(home.id) as VillagePlaceId,
    nameId,
    age: div(days, 365),
    occupation: child ? "CHILD" : workplace === null ? "HOUSEHOLD" : "WORKER",
    workplace,
  };
  return true;
}

function assignHome(plan: Allocation, home: HouseholdPlan, rotation: number): boolean {
  if (home.child !== null && !assign(plan, home, home.child, rotation, false)) return false;
  return home.adults.every((id, i) =>
    assign(plan, home, id, rotation, i < plan.request.parentsPerChild),
  );
}

/** Draw ages after allocating children, conditioning each parent's lower bound on the birth. */
export function allocateFounders(request: PopulationRequest): Result<Allocation, PopulationError> {
  const book: Book = { request, draws: [] };
  const offset = sample(book, 1, 0, request.households);
  const rotation = sample(book, 2, 0, request.population - request.children);
  const cash = startingCash(book);
  if (offset === null || rotation === null || cash === null) return err({ code: "INVALID_DRAW" });
  const homes = distribute(request, offset);
  const workshops = Array.from(
    { length: request.workshops },
    (_, i) => (request.households + i) as VillagePlaceId,
  );
  const square = (request.households + workshops.length) as VillagePlaceId;
  const plan: Allocation = { ...book, homes, cash, people: [], days: [], workshops, square };
  if (!homes.every((home) => assignHome(plan, home, rotation)))
    return err({ code: "INVALID_DRAW" });
  return ok(plan);
}
