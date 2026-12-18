/** Scoring of the social holdout from verified, recorded answers. */
import { SOCIAL_ATTITUDES } from "./social-routing.ts";

function matrix(rows, expected, predicted) {
  const counts = new Map();
  for (const row of rows) {
    const key = `${expected(row)}:${predicted(row)}`;
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  return Object.fromEntries([...counts.entries()].sort(([a], [b]) => a.localeCompare(b)));
}

export function interval(hits, n) {
  if (n === 0) return null;
  const z = 1.96;
  const p = hits / n;
  const denominator = 1 + z ** 2 / n;
  const center = (p + z ** 2 / (2 * n)) / denominator;
  const half = (z * Math.sqrt((p * (1 - p)) / n + z ** 2 / (4 * n ** 2))) / denominator;
  return [Math.max(0, center - half), Math.min(1, center + half)].map((value) =>
    Number(value.toFixed(4)),
  );
}

export function sum(items, read) {
  return items.reduce((acc, item) => acc + read(item), 0);
}

function calibration(rows) {
  const points = rows.flatMap(({ truth, cell }) => {
    const { choice, probabilities } = cell.answers.atitude;
    const confidence = probabilities?.[choice];
    return confidence === undefined
      ? []
      : [{ confidence, correct: Number(choice === truth.atitude) }];
  });
  const bins = [0, 1, 2, 3, 4].map((index) => {
    const members = points.filter(
      ({ confidence }) => Math.min(4, Math.floor(confidence * 5)) === index,
    );
    const n = members.length;
    return {
      lower: index / 5,
      n,
      accuracy: n ? sum(members, ({ correct }) => correct) / n : null,
      meanConfidence: n ? sum(members, ({ confidence }) => confidence) / n : null,
    };
  });
  return {
    recorded: points.length,
    missing: rows.length - points.length,
    ece: points.length
      ? sum(bins, (bin) => bin.n * Math.abs(bin.accuracy - bin.meanConfidence)) / points.length
      : null,
    bins,
  };
}

function macroF1(rows, key, labels) {
  const f1 = labels.flatMap((label) => {
    const expected = rows.filter(({ truth }) => truth[key] === label);
    const predicted = rows.filter(({ cell }) =>
      key === "atitude"
        ? cell.answers.atitude.choice === label
        : cell.answers.limite_explicito.noul >= 0.5 === label,
    );
    const denominator = expected.length + predicted.length;
    return denominator
      ? [(2 * expected.filter((row) => predicted.includes(row)).length) / denominator]
      : [];
  });
  return f1.length ? sum(f1, (value) => value) / f1.length : null;
}

function ordinalLoss(weights, score) {
  const buckets = Array.from({ length: 9 }, (_, i) => weights[String(i)]);
  if (buckets.some((value) => value === undefined)) return null;
  let cumulative = 0;
  let error = 0;
  for (let i = 0; i < 8; i += 1) {
    cumulative += buckets[i];
    error += (cumulative - Number(score <= i)) ** 2;
  }
  return error / 8;
}

function averageLoss(values) {
  const measured = values.filter((value) => value !== null);
  return {
    recorded: measured.length,
    mean: measured.length ? sum(measured, (value) => value) / measured.length : null,
  };
}

function modelLosses(rows) {
  const categorical = rows.map(({ cell, truth }) => {
    const weights = cell.answers.atitude.probabilities;
    if (!weights) return null;
    return (
      sum(SOCIAL_ATTITUDES, (label) => (weights[label] - Number(truth.atitude === label)) ** 2) / 2
    );
  });
  const ordinal = rows.map(({ cell, truth }) => {
    const weights = cell.answers.tensao_observavel.probabilities;
    return weights ? ordinalLoss(weights, truth.tensao_observavel) : null;
  });
  const binary = rows.map(
    ({ cell, truth }) => (cell.answers.limite_explicito.noul - Number(truth.limite_explicito)) ** 2,
  );
  return {
    attitudeBrier: averageLoss(categorical),
    boundaryBrier: averageLoss(binary),
    ordinal: averageLoss(ordinal),
  };
}

export function scoreModel(primary) {
  const hits = primary.filter(
    ({ cell, truth }) => cell.answers.atitude.choice === truth.atitude,
  ).length;
  const boundary = (row) => row.cell.answers.limite_explicito.noul >= 0.5;
  return {
    primaryScored: primary.length,
    primaryAttitudeCorrect: hits,
    primaryAttitudeInterval: interval(hits, primary.length),
    attitudeMacroF1: macroF1(primary, "atitude", SOCIAL_ATTITUDES),
    boundaryMacroF1: macroF1(primary, "limite_explicito", [true, false]),
    attitudeConfusion: matrix(
      primary,
      ({ truth: expected }) => expected.atitude,
      ({ cell }) => cell.answers.atitude.choice,
    ),
    boundaryConfusion: matrix(primary, ({ truth }) => truth.limite_explicito, boundary),
    meanAbsoluteTensionError: primary.length
      ? sum(primary, ({ cell, truth: expected }) =>
          Math.abs(cell.answers.tensao_observavel.score - expected.tensao_observavel),
        ) / primary.length
      : null,
    calibration: calibration(primary),
    losses: modelLosses(primary),
  };
}
