/** A desired tenure has no intrinsic bonus. Only changes of distinct deficits earn points. */
import { BP_SCALE, div, mulBp } from "../domain/math.ts";
import type { Memory, Residence, Target } from "./material-schema.ts";
import { valueOfTarget, type VillageValues } from "./values.ts";

function ideal(values: VillageValues, id: number) {
  const evidence = valueOfTarget(values, { kind: "IDEAL", id });
  const identity = evidence?.identity ?? 0;
  const origins =
    evidence?.history.filter((row) => row.axis === "IDENTITY").map((row) => row.alias) ?? [];
  return { weight: 2000 + mulBp(8000, identity), origins };
}

function attachment(values: VillageValues, home: number | null) {
  if (home === null) return 0;
  return valueOfTarget(values, { kind: "HOME", id: home })?.attachment ?? 0;
}

function deficit(place: Residence, values: VillageValues, reference: number, fear: number) {
  return {
    SHELTER: place.home === null ? BP_SCALE : 0,
    PRIVACY: BP_SCALE - place.privacy,
    STABILITY: Math.max(fear, BP_SCALE - place.stability),
    AUTONOMY: BP_SCALE - place.autonomy,
    PRESTIGE: Math.max(0, reference - place.prestige),
    ATTACHMENT: BP_SCALE - attachment(values, place.home),
  };
}

/** The current gap may disappear while all identity-based weights persist. */
export function needsOf(values: VillageValues, history: Memory) {
  const { current, reference, fear } = history;
  const gap = deficit(current, values, reference?.standard ?? 0, fear?.fear ?? 0);
  const source = valueOfTarget(values, { kind: "HOME", id: current.home });
  return {
    SHELTER: { gap: gap.SHELTER, weight: BP_SCALE, origins: [current.alias] },
    PRIVACY: { gap: gap.PRIVACY, ...ideal(values, 601) },
    STABILITY: { gap: gap.STABILITY, ...ideal(values, 602) },
    AUTONOMY: { gap: gap.AUTONOMY, ...ideal(values, 603) },
    PRESTIGE: { gap: gap.PRESTIGE, ...ideal(values, 604) },
    ATTACHMENT: {
      gap: gap.ATTACHMENT,
      weight: BP_SCALE,
      origins:
        source?.history.filter((entry) => entry.axis === "ATTACHMENT").map((row) => row.alias) ??
        [],
    },
  };
}

export type Needs = ReturnType<typeof needsOf>;

function gain(need: { gap: number; weight: number }, after: number) {
  return mulBp(need.gap - after, need.weight);
}

function housing(need: Needs, after: ReturnType<typeof deficit>) {
  return {
    SHELTER: gain(need.SHELTER, after.SHELTER),
    PRIVACY: gain(need.PRIVACY, after.PRIVACY),
    STABILITY: gain(need.STABILITY, after.STABILITY),
    AUTONOMY: gain(need.AUTONOMY, after.AUTONOMY),
    PRESTIGE: gain(need.PRESTIGE, after.PRESTIGE),
    ATTACHMENT: gain(need.ATTACHMENT, after.ATTACHMENT),
    UTILITY: 0,
  };
}

function heldAtCut(history: Memory, id: number) {
  const record = history.signals.findLast((row) => row.kind === "ITEM" && row.item === id);
  return record?.kind === "ITEM" && record.owned;
}

function possession(values: VillageValues, id: number, history: Memory) {
  const held = heldAtCut(history, id);
  const item = valueOfTarget(values, { kind: "OBJECT", id }) ?? {
    identity: 0,
    utility: 0,
    attachment: 0,
    history: [],
  };
  const weight = 5000 + div(item.identity, 2);
  const gap = held ? 0 : item.utility;
  const { attachment } = item;
  const origins = item.history.map((row) => row.alias);
  const effects = {
    SHELTER: 0,
    PRIVACY: 0,
    STABILITY: 0,
    AUTONOMY: 0,
    PRESTIGE: 0,
    ATTACHMENT: held ? 0 : attachment,
    UTILITY: mulBp(gap, weight),
  };
  return { effects, object: { gap, weight, attachment, origins } };
}

/** Score conditional relief at a shared horizon without extrapolating outcomes or choosing a plan. */
export function effectsOf(goal: Target, history: Memory, values: VillageValues, needs: Needs) {
  if (goal.kind === "ACQUIRE") return possession(values, goal.target, history);
  const exit = {
    ...history.current,
    home: null,
    privacy: 0,
    autonomy: BP_SCALE,
    stability: 0,
    prestige: 0,
  };
  const after = deficit(goal.features ?? exit, values, history.reference?.standard ?? 0, 0);
  return { effects: housing(needs, after), object: null };
}
