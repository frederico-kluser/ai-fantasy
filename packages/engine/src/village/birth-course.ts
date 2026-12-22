/** Fixed opportunity thresholds, one effective course and a single settlement. */
import { err, ok } from "../domain/result.ts";
import { enrollBirth } from "./birth-enroll.ts";
import { homeOf } from "./birth-household.ts";
import { BIRTH_TERM, type BirthOpportunity } from "./birth-schema.ts";
import { lost } from "./birth-support.ts";
import type {
  BirthDecision,
  BirthResult,
  VillageBirthCase,
  VillageBirthState,
} from "./birth-types.ts";
import type { Instant } from "./calendar.ts";
import { drawAddress, drawVillage } from "./draws.ts";
import { lifePositionOf } from "./life-state.ts";

const THRESHOLDS = {
  START: { STEADY: 5000, STRAINED: 2500 },
  OUTCOME: { STEADY: 9000, STRAINED: 7500 },
} as const;
const PURPOSE = { START: 50, OUTCOME: 51 } as const;

interface Decision {
  readonly accepted: boolean;
  readonly evidence: readonly BirthDecision[];
}

function decide(
  state: VillageBirthState,
  row: BirthOpportunity,
  stage: BirthDecision["stage"],
): BirthResult<Decision> {
  if (row.mode === "DIRECTED") {
    return ok({ accepted: stage === "START" || row.outcome === "BIRTH", evidence: [] });
  }
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    purpose: PURPOSE[stage],
    entity: row.carrier,
    instant: state.life.instant,
    cause: row.fact,
    position: 0,
  });
  const draw = drawVillage(state.family.key, address, { kind: "UNIFORM", bound: 10000 });
  if (!draw.ok) return err({ code: "INVALID_DRAW" });
  const threshold = THRESHOLDS[stage][row.context];
  return ok({
    accepted: draw.value.outcome < threshold,
    evidence: [{ stage, threshold, receipt: draw.value.receipt }],
  });
}

function initialCase(
  state: VillageBirthState,
  row: BirthOpportunity,
): BirthResult<VillageBirthCase> {
  const { fact: caseId, at, carrier } = row;
  const household = homeOf(state, carrier);
  const base = { caseId, at, carrier, household, stageAt: null, dueAt: null, finishedAt: at };
  if (lost(state, carrier) || lifePositionOf(state.life, carrier)?.stage !== "ADULT") {
    return ok({ ...base, phase: "INELIGIBLE", decisions: [] });
  }
  const start = decide(state, row, "START");
  if (!start.ok) return start;
  const decisions = start.value.evidence;
  if (!start.value.accepted) return ok({ ...base, phase: "NOT_STARTED", decisions });
  const dueAt = (at + BIRTH_TERM) as Instant;
  return ok({ ...base, dueAt, finishedAt: null, phase: "EARLY", decisions });
}

/** Eligibility is assessed once, even for a directed case. */
export function considerBirth(
  state: VillageBirthState,
  row: BirthOpportunity,
): BirthResult<VillageBirthState> {
  if (state.cases.some((c) => c.carrier === row.carrier && c.finishedAt === null)) {
    return err({ code: "OVERLAPPING_CASE" });
  }
  const record = initialCase(state, row);
  if (!record.ok) return record;
  return ok({ ...state, cases: [...state.cases, record.value] });
}

function replace(state: VillageBirthState, current: VillageBirthCase): VillageBirthState {
  return {
    ...state,
    cases: state.cases.map((row) => (row.caseId === current.caseId ? current : row)),
  };
}

/** A cancelled or unsuccessful case keeps its evidence and cannot produce an infant. */
export function progressBirth(
  state: VillageBirthState,
  row: BirthOpportunity,
): BirthResult<VillageBirthState> {
  const prior = state.cases.find((c) => c.caseId === row.fact);
  if (prior === undefined || prior.finishedAt !== null) return ok(state);
  const at = state.life.instant;
  if (prior.phase === "EARLY") {
    return ok(replace(state, { ...prior, phase: "LATE", stageAt: at }));
  }
  if (at !== prior.dueAt) return err({ code: "INVALID_BIRTH" });
  const outcome = decide(state, row, "OUTCOME");
  if (!outcome.ok) return outcome;
  const decisions = [...prior.decisions, ...outcome.value.evidence];
  const phase = outcome.value.accepted ? "BORN" : "NO_BIRTH";
  const closed = replace(state, { ...prior, phase, finishedAt: at, decisions });
  return outcome.value.accepted ? enrollBirth(closed, row) : ok(closed);
}
