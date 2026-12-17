/** Measures candidate rules against provisional synthetic labels and archived Decision 2 cells. */
import {
  attitudeCue,
  exactBoundary,
  smoothedEvidence,
  type SocialAttitude,
} from "./social-routing.ts";

export interface RoutingCase {
  readonly id: string;
  readonly state: { readonly trecho: string };
  readonly expected: { readonly atitude: SocialAttitude; readonly limite_explicito: boolean };
}

export interface ArchivedCell {
  readonly caseId: string;
  readonly rep: number;
  readonly status: string;
  readonly costUsd: number;
  readonly inputTokens: number;
  readonly answers: {
    readonly atitude: {
      readonly choice: SocialAttitude;
      readonly probabilities?: Record<string, number> | undefined;
    };
    readonly limite_explicito: { readonly noul: number };
  };
}

function familyOf(id: string): string {
  return id.slice(0, 3);
}

function observations(cases: readonly RoutingCase[]) {
  return cases.map((row) => ({
    row,
    family: familyOf(row.id),
    cue: attitudeCue(row.state.trecho),
    exact: exactBoundary(row.state.trecho),
  }));
}

function bin(cases: ReturnType<typeof observations>, cue: SocialAttitude, family?: string) {
  const members = cases.filter(
    (value) => value.cue === cue && (family === undefined || family === value.family),
  );
  const correct = members.filter(({ row }) => row.expected.atitude === cue).length;
  return {
    observed: members.length,
    correct,
    accuracyBp: smoothedEvidence(correct, members.length),
  };
}

function selectedRows(
  training: ReturnType<typeof observations>,
  evaluation: ReturnType<typeof observations>,
  threshold: number,
) {
  return evaluation.filter(
    ({ cue }) => cue !== null && (bin(training, cue).accuracyBp ?? -1) >= threshold,
  );
}

function coverage(
  training: ReturnType<typeof observations>,
  evaluation: ReturnType<typeof observations>,
) {
  return [0, 6500, 7500, 8500, 9000, 9500].map((accuracyBp) => {
    const selected = selectedRows(training, evaluation, accuracyBp);
    const errors = selected.filter(({ cue, row }) => cue !== row.expected.atitude).length;
    return {
      minimumBp: accuracyBp,
      observed: evaluation.length,
      selected: selected.length,
      errors,
    };
  });
}

function modelEvidence(cell: ArchivedCell, expected: RoutingCase["expected"]) {
  const { atitude, limite_explicito } = cell.answers;
  const probability = atitude.probabilities?.[expected.atitude] ?? null;
  return {
    choiceCorrect: Number(atitude.choice === expected.atitude),
    limitCorrect: Number(limite_explicito.noul >= 0.5 === expected.limite_explicito),
    confidenceOnExpected: probability,
    inputTokens: cell.inputTokens,
    costUsd: cell.costUsd,
  };
}

function pairedCells(cases: readonly RoutingCase[], archive: readonly ArchivedCell[]) {
  const expected = new Map(cases.map(({ id, expected }) => [id, expected]));
  const ids = new Set(archive.map(({ caseId, rep }) => `${caseId}:${String(rep)}`));
  if (ids.size !== cases.length * 2 || archive.length !== ids.size) {
    throw new RangeError("archived responses must cover the two repetitions of each story");
  }
  return archive.map((cell) => {
    const label = expected.get(cell.caseId);
    if (label === undefined || cell.status !== "ok")
      throw new RangeError("unmatched or invalid response");
    return modelEvidence(cell, label);
  });
}

function sum<K extends "choiceCorrect" | "limitCorrect" | "inputTokens" | "costUsd">(
  rows: ReturnType<typeof pairedCells>,
  field: K,
): number {
  return rows.reduce((total, row) => total + row[field], 0);
}

function summarizeModel(cases: readonly RoutingCase[], archive: readonly ArchivedCell[]) {
  const rows = pairedCells(cases, archive);
  return {
    calls: rows.length,
    correctAttitude: sum(rows, "choiceCorrect"),
    correctBoundary: sum(rows, "limitCorrect"),
    inputTokens: sum(rows, "inputTokens"),
    costUsd: Number(sum(rows, "costUsd").toFixed(7)),
    missingDistributions: rows.filter(({ confidenceOnExpected }) => confidenceOnExpected === null)
      .length,
  };
}

function perFamily(
  training: ReturnType<typeof observations>,
  evaluation: ReturnType<typeof observations>,
) {
  const families = [...new Set(evaluation.map(({ family }) => family))].sort();
  return families.map((family) => {
    const compared = evaluation.filter((each) => each.family === family);
    const cues = [...new Set(compared.flatMap(({ cue }) => (cue === null ? [] : [cue])))].sort();
    return {
      family,
      stories: compared.length,
      bins: cues.map((cue) => ({ cue, ...bin(training, cue, family) })),
    };
  });
}

/** Freezes evidence in development and evaluates rule coverage only in calibration. */
export function compareSocialRoutes(
  development: readonly RoutingCase[],
  calibration: readonly RoutingCase[],
  reference: readonly ArchivedCell[],
) {
  const training = observations(development);
  const evaluation = observations(calibration);
  const exact = evaluation.filter((value) => value.exact);
  return {
    developmentStories: training.length,
    calibrationStories: evaluation.length,
    exactBoundary: {
      applicable: exact.length,
      correct: exact.filter(({ row }) => row.expected.limite_explicito).length,
    },
    hypotheticalPooledCurve: coverage(training, evaluation),
    independentBins: perFamily(training, evaluation),
    decision2: summarizeModel(calibration, reference),
    promotedFamilies: [],
    simulatedCostAvoidedUsd: 0,
    physicalCallsAvoided: 0,
  };
}
