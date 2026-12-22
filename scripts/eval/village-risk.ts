/** Synthetic paired controls for MEN-04. No applied acts, real event draws or model invocations. */
import {
  assessVillageRisk,
  hashState,
  proposeVillageAction,
  type VillageRiskContext,
  type VillageRiskRequest,
} from "@ai-fantasy/engine";
import { must } from "./village-encounter-fixtures.ts";
import { DRAW, FOOD, POLICY, RING, START, missionContext } from "./village-risk-fixtures.ts";
import { checkRiskTable } from "./village-risk-grid.ts";
export { checkRiskTable };

const tolerance = { kind: "TOLERANCE", rho: 10000 } as const;
const asymmetric = { kind: "ASYMMETRIC", lambda: 20000 } as const;
const support = { ...POLICY, stakes: [FOOD] };
const waiting = { proposition: 8, version: 1, loss: -10 };

function assess(context: VillageRiskContext, change: Partial<VillageRiskRequest> = {}) {
  return must(assessVillageRisk(context, { ...POLICY, ...change }));
}

function utility(context: VillageRiskContext, change: Partial<VillageRiskRequest>) {
  return assess(context, change).options[1]?.utility;
}
function utilities(context: VillageRiskContext) {
  const control = assess(context);
  const certain = assess(context, { selfConfidence: 10000 });
  const personal = assess(context, support);
  const repeated = assess(context, { stakes: [FOOD, FOOD] });
  return {
    control: control.options[1]?.utility,
    downside: control.options[1]?.downside,
    cautious: utility(context, { variant: tolerance }),
    courageous: utility(context, { variant: tolerance, courage: 10000 }),
    asymmetric: utility(context, { variant: asymmetric }),
    supported: personal.options[1]?.utility,
    combined: assess(context, { stakes: [RING, FOOD] }).options[1]?.utility,
    waiting: assess(context, { waiting }).options.at(-1)?.utility,
    pressured: assess(context, { waiting, pressure: 10000 }).options.at(-1)?.utility,
    confidenceSame: hashState({ ...control, selfConfidence: 10000 }) === hashState(certain),
    duplicateSame: hashState(personal) === hashState(repeated),
    full: control.options[1]?.estimate,
    recent: assess(context, { intelligence: 0 }).options[1]?.estimate,
    best: control.best,
    after: personal.best,
  };
}

function proposed(context: VillageRiskContext, replay = false) {
  const policy: unknown = replay ? JSON.parse(JSON.stringify(support)) : support;
  const draw: unknown = replay ? JSON.parse(JSON.stringify(DRAW)) : DRAW;
  return must(proposeVillageAction(context, policy, draw));
}

function extreme() {
  const context = missionContext(false, false, true);
  const request = { ...support, impulsivity: 10000, paralysis: 10000, pressure: 10000 };
  const result = must(proposeVillageAction(context, request, DRAW));
  const { reason, weight } = result.panel.options[1] ?? {};
  const chosen = result.selected.source;
  if (reason !== "URGENT" || weight !== 0 || chosen !== "WAIT")
    throw new Error("Invalid emergency admission");
  return { reason, weight, chosen, mass: result.receipt.mass };
}

function divergence(first: string, last: string) {
  return first === last ? null : [START, START];
}

/** Enumerate the fixed R07 controls and reopen the same archive and goal inputs. */
export function observeVillageRisk() {
  const context = missionContext();
  const snapshot = hashState(context);
  const initial = hashState(assess(context));
  const result = proposed(context);
  const final = hashState(result);
  const restored = hashState(proposed(missionContext(true), true));
  const late = missionContext(false, true);
  return {
    ...utilities(context),
    emergency: extreme(),
    snapshot,
    initial,
    final,
    restored,
    unchanged: snapshot === hashState(context),
    divergence: divergence(initial, hashState(result.panel)),
    lateDivergence: divergence(final, hashState(proposed(late))),
    replayDivergence: divergence(final, restored),
    window: [result.panel.at, result.panel.until],
    selected: result.selected,
    receipt: result.receipt,
  };
}

function measured() {
  const result = observeVillageRisk();
  const durations = Array.from({ length: 20 }, () => {
    const before = performance.now();
    if (hashState(observeVillageRisk()) !== hashState(result))
      throw new Error("Risk replay mismatch");
    return performance.now() - before;
  }).sort((a, b) => a - b);
  const meanMs = durations.reduce((sum, value) => sum + value, 0) / durations.length;
  return {
    ...result,
    runs: durations.length,
    meanMs,
    p95Ms: durations.at(18),
    grid: checkRiskTable(),
  };
}

if (import.meta.main) console.log(JSON.stringify(measured(), null, 2));
