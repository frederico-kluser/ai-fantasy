/** Reproducible two-block control and symmetric bed queue (LAR-06, R01). */
import { readFileSync } from "node:fs";

import {
  allocateVillageDay,
  createVillageLedger,
  emptyVillageVisits,
  hashState,
  runRoutineQueue,
  type RoutineQueueOutcome,
  type RoutineQueueRequest,
} from "@ai-fantasy/engine";
import { z } from "zod";

import { loadFoundation, loadOpening } from "./village-ledgers.ts";

const caseSchema = z
  .strictObject({
    formatVersion: z.literal(1),
    drawKey: z.strictObject({ low: z.uint32(), high: z.uint32() }),
    blockSeconds: z.int().positive(),
    restA: z.int().positive(),
    restB: z.int().positive(),
    shiftA: z.int().positive(),
    bed: z.uint32(),
    workshop: z.uint32(),
    contests: z.int().positive(),
  })
  .refine((row) => row.bed !== row.workshop);
const sample = caseSchema.parse(
  JSON.parse(
    readFileSync(new URL("../../eval/village/routines/case.json", import.meta.url), "utf8"),
  ),
);

type Claim = RoutineQueueRequest["slots"][number]["claims"][number];
type Slot = RoutineQueueRequest["slots"][number];
type Policy = "IMMEDIATE" | "LOTTERY" | "RESERVE";
type Bed = 0 | 1 | null;

interface Conditions {
  readonly shiftKnown?: boolean;
  readonly acceptsWait?: boolean;
  readonly urgent?: boolean;
}

interface Plan {
  readonly first: Bed;
  readonly second: Bed;
  readonly work: boolean;
}

function relief(holder: Bed): number {
  if (holder === null) return 0;
  return holder === 0 ? sample.restA : sample.restB;
}

function gain(plan: Plan): number {
  return relief(plan.first) + relief(plan.second) + (plan.work ? sample.shiftA : 0);
}

// This oracle enumerates legal assignments without calling the engine or any policy.
function legal(plan: Plan, globalLock: boolean): boolean {
  if (plan.first !== null && plan.first === plan.second) return false;
  if (plan.work && (plan.first !== 0 || plan.second === 0)) return false;
  return !(globalLock && plan.work && plan.second !== null);
}

function enumerate(globalLock: boolean): readonly Plan[] {
  const assignments = [null, 0, 1] as const;
  const plans: Plan[] = [];
  for (const first of assignments) {
    for (const second of assignments) {
      plans.push({ first, second, work: false }, { first, second, work: true });
    }
  }
  return plans.filter((plan) => legal(plan, globalLock));
}

function claim(holder: number, operationId: number): Claim {
  return {
    holder,
    operationId,
    urgency: 1,
    deadline: null,
    known: true,
    allowed: true,
    consented: true,
    used: true,
  };
}

function interval(index: number, claims: Claim[]): Slot {
  return {
    from: index * sample.blockSeconds,
    until: (index + 1) * sample.blockSeconds,
    claims,
  };
}

function resolve(resource: number, slots: Slot[]): RoutineQueueOutcome {
  const result = runRoutineQueue({
    formatVersion: sample.formatVersion,
    drawKey: sample.drawKey,
    resource,
    slots,
  });
  if (!result.ok) throw new Error(`Invalid routine fixture: ${result.error.code}`);
  return result.value;
}

function firstClaims(policy: Policy, conditions: Conditions): Claim[] {
  const a = claim(0, 0);
  const b = claim(1, 1);
  if (policy === "LOTTERY") return [a, b];
  const informed = conditions.shiftKnown !== false && conditions.acceptsWait !== false;
  if (policy === "RESERVE" && informed) {
    return [
      { ...a, deadline: 0 },
      { ...b, urgency: conditions.urgent === true ? 2 : 1 },
    ];
  }
  return [
    { ...a, urgency: sample.restA },
    { ...b, urgency: sample.restB },
  ];
}

function holderOf(result: RoutineQueueOutcome, index = 0): 0 | 1 {
  const holder = result.slots[index]?.holder;
  if (holder === 0) return 0;
  if (holder === 1) return 1;
  throw new Error("Missing grant in the closed two-person fixture");
}

function finishPlan(first: 0 | 1, conditions: Conditions): Plan {
  const other = first === 0 ? 1 : 0;
  const second = holderOf(resolve(sample.bed, [interval(1, [claim(other, 2)])]));
  const work =
    first === 0 &&
    conditions.shiftKnown !== false &&
    holderOf(resolve(sample.workshop, [interval(1, [claim(0, 3)])])) === 0;
  const plan = { first, second, work };
  if (!legal(plan, false)) throw new Error("Illegal assignment in the routine control");
  return plan;
}

function play(policy: Policy, conditions: Conditions = {}) {
  const firstRound = resolve(sample.bed, [interval(0, firstClaims(policy, conditions))]);
  const plan = finishPlan(holderOf(firstRound), conditions);
  return { plan, gain: gain(plan), draws: firstRound.state.draws.receipts };
}

// The defective control discards the first block and therefore forgets the wasted grant.
function renewal() {
  const first = interval(0, [{ ...claim(0, 0), used: false }]);
  const next = interval(1, [{ ...claim(0, 1), urgency: 2 }, claim(1, 2)]);
  return {
    continuous: holderOf(resolve(sample.bed, [first, next]), 1),
    reset: holderOf(resolve(sample.bed, [next])),
  };
}

/** Compares policies against a finite independent maximum and its broken control. */
export function evaluateRoutineControl(conditions: Conditions = {}) {
  const legalPlans = enumerate(false);
  const immediate = play("IMMEDIATE");
  const lottery = play("LOTTERY");
  const reservation = play("RESERVE", conditions);
  const branches = [gain(finishPlan(0, {})), gain(finishPlan(1, {}))];
  return {
    immediate: immediate.gain,
    lottery: {
      numerator: branches.reduce((sum, n) => sum + n, 0),
      denominator: branches.length,
      branches,
      sample: lottery,
    },
    reservation: reservation.gain,
    chosen: reservation.plan,
    renewal: renewal(),
    legalPlans: legalPlans.length,
    maximum: Math.max(...legalPlans.map(gain)),
    globalLock: Math.max(...enumerate(true).map(gain)),
  };
}

/** Counts actual reservations and their overlaps, independently of the reported winners. */
export function repeatBedQueue(reverse: boolean) {
  const slots = Array.from({ length: sample.contests }, (_, index) => {
    const claims = [claim(0, index * 2), claim(1, index * 2 + 1)];
    return interval(index, reverse ? claims.reverse() : claims);
  });
  const result = resolve(sample.bed, slots);
  const grants = result.state.effects.filter((effect) => effect.kind === "RESERVE");
  const overlaps = grants.filter((grant, index) =>
    grants.slice(0, index).some((prior) => prior.start < grant.end && grant.start < prior.end),
  );
  const uses = [0, 1].map(
    (holder) => result.slots.filter((row) => row.holder === holder && row.used).length,
  );
  return {
    grants: grants.length,
    uses,
    overlaps: overlaps.length,
    consecutive: grants.filter((grant, index) => grants[index - 1]?.holder === grant.holder).length,
    draws: result.state.draws.receipts.length,
    hash: hashState(result),
  };
}

/** Run one external request from the same foundations as the LAR-04 demonstration. */
export function observeRoutineDay() {
  const foundation = loadFoundation();
  const opened = createVillageLedger(foundation, loadOpening());
  if (!opened.ok) throw new Error(`Invalid opening: ${opened.error.code}`);
  const path = new URL("../../eval/village/routines/day.json", import.meta.url);
  const raw: unknown = JSON.parse(readFileSync(path, "utf8"));
  const ctx = { foundation, ledger: opened.value, visits: emptyVillageVisits() };
  const result = allocateVillageDay(ctx, raw);
  if (!result.ok) throw new Error(`Invalid day: ${result.error.code}`);
  const { money, time, journal, ledger } = result.value;
  return { money, time, journal, receipts: ledger.receipts, hash: hashState(result.value) };
}

if (import.meta.main) {
  const observation = {
    day: observeRoutineDay(),
    control: evaluateRoutineControl(),
    hidden: evaluateRoutineControl({ shiftKnown: false }).reservation,
    declined: evaluateRoutineControl({ acceptsWait: false }).reservation,
    urgent: evaluateRoutineControl({ urgent: true }).reservation,
    queue: repeatBedQueue(false),
    reversed: repeatBedQueue(true),
  };
  console.log(JSON.stringify(observation, null, 2));
}
