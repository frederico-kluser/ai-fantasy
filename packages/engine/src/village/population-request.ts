/** Strict quotas of the synthetic founder profile. Request numbers are never rounded. */
import { z } from "zod";
import { div } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { drawKeySchema } from "./checkpoint-state-schema.ts";
import type { DrawKey } from "./draws.ts";
import type { PopulationRequest, PopulationError } from "./population-types.ts";

const size = z.int().min(1).max(300);
const adult = z.int().min(18).max(64);
const child = z.int().min(1).max(17);
const amount = z.int().min(1).max(1_000_000);
const requestSchema = z.strictObject({
  formatVersion: z.literal(1),
  population: z.int(),
  key: drawKeySchema,
  households: size,
  children: size.or(z.literal(0)),
  parentsPerChild: z.union([z.literal(1), z.literal(2)]),
  homeCapacity: size,
  adultAge: z.strictObject({ min: adult, max: adult }),
  childAge: z.strictObject({ min: child, max: child }),
  workers: size,
  workshops: size,
  placesPerWorkshop: size,
  nameCount: z.int().min(1).max(16),
  resources: z.strictObject({
    cashPerHome: amount,
    cashSpread: amount.or(z.literal(0)),
    foodPerPerson: amount,
    waterPerPerson: amount,
    cashPerWorkshop: amount,
    grainPerWorkshop: amount,
    costPerHome: amount,
  }),
});

/** Mutable by replacement before validation. Population size is a founding constraint only. */
export function populationPreset(population: number, key: DrawKey): PopulationRequest {
  const sizeForDefaults =
    Number.isSafeInteger(population) && population >= 100 && population <= 300 ? population : 100;
  const workers = div(sizeForDefaults, 2);
  return {
    formatVersion: 1,
    population,
    key: { ...key },
    households: div(sizeForDefaults + 3, 4),
    children: div(sizeForDefaults, 4),
    parentsPerChild: 2,
    homeCapacity: 6,
    adultAge: { min: 18, max: 64 },
    childAge: { min: 1, max: 17 },
    workers,
    workshops: div(workers + 24, 25),
    placesPerWorkshop: 32,
    nameCount: 16,
    resources: {
      cashPerHome: 80,
      cashSpread: 10,
      foodPerPerson: 30,
      waterPerPerson: 45,
      cashPerWorkshop: 900,
      grainPerWorkshop: 300,
      costPerHome: 600,
    },
  };
}

function familyFailure(r: PopulationRequest): PopulationError | null {
  if (r.adultAge.min > r.adultAge.max || r.childAge.min > r.childAge.max)
    return { code: "INVALID_REQUEST", field: "age" };
  const reserved = r.households + r.children * (r.parentsPerChild - 1);
  if (r.children > r.households || reserved > r.population - r.children)
    return { code: "INFEASIBLE_KINSHIP", field: "households" };
  if (r.children > 0 && r.adultAge.max < r.childAge.max + 18)
    return { code: "INFEASIBLE_KINSHIP", field: "adultAge" };
  if (r.children > 0 && r.homeCapacity <= r.parentsPerChild)
    return { code: "INSUFFICIENT_HOUSING", field: "homeCapacity" };
  return null;
}

function quotas(r: PopulationRequest): PopulationError | null {
  if (r.population < 100 || r.population > 300) return { code: "FOUNDING_RANGE" };
  const problem = familyFailure(r);
  if (problem) return problem;
  if (r.homeCapacity * r.households < r.population) return { code: "INSUFFICIENT_HOUSING" };
  if (r.workers > r.population - r.children || r.workers < r.workshops)
    return { code: "INSUFFICIENT_WORKERS" };
  if (r.workers > r.workshops * r.placesPerWorkshop) return { code: "INSUFFICIENT_JOBS" };
  if (r.resources.cashSpread >= r.resources.cashPerHome)
    return { code: "INVALID_RESOURCES", field: "cashSpread" };
  return null;
}

/** Decode before allocating any world records. */
export function readPopulationRequest(raw: unknown): Result<PopulationRequest, PopulationError> {
  const parsed = requestSchema.safeParse(raw);
  if (!parsed.success)
    return err({ code: "INVALID_REQUEST", field: parsed.error.issues[0]?.path.join(".") ?? "" });
  const problem = quotas(parsed.data);
  return problem === null ? ok(parsed.data) : err(problem);
}
