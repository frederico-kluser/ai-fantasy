/** Recover comparable first-person trials, without inferring attempts from retellings. */
import { BP_SCALE, div } from "../domain/math.ts";
import { projectVillageArchive, type ProjectedNews } from "./archive.ts";
import { parseVillageArchive } from "./archive-schema.ts";
import type { Branch, Estimate, Policy, Row, VillageRiskContext } from "./risk-schema.ts";

interface Trial {
  at: number;
  cause: number;
  proposition: number;
  version: number;
}
export type History = Map<number, Trial[]>;

function direct({ perception, receipt, lineage }: ProjectedNews) {
  return (
    perception.perspective === "DIRECT" &&
    perception.observer === receipt.resident &&
    lineage.depth === 0
  );
}

function matchingEvent(copy: ProjectedNews) {
  const matching = copy.claims.every(
    (row) =>
      row.origin === "DIRECT_HISTORY" &&
      row.subject?.kind === "EVENT" &&
      row.subject.alias === copy.occurrence,
  );
  return matching && copy.claims.length === 4;
}
function observed(copy: ProjectedNews): Trial | null {
  if (!direct(copy) || !matchingEvent(copy)) return null;
  const fields = new Map(copy.claims.map((row) => [row.attribute, row.value]));
  if (fields.get("FLAG") !== 704) return null;
  const cause = fields.get("COUNT") ?? 0;
  const proposition = fields.get("TERM") ?? 0;
  const version = fields.get("VALUE") ?? 0;
  if (Math.min(cause, proposition, version) <= 0) return null;
  return { cause, proposition, version, at: copy.receipt.receivedAt };
}

function byTopic(trials: Trial[]): History | null {
  const history: History = new Map();
  const known = new Map<number, Trial>();
  for (const trial of trials.sort((a, b) => a.at - b.at || a.cause - b.cause)) {
    const { proposition, cause, version } = trial;
    const previous = known.get(cause);
    if (previous && (previous.proposition !== proposition || previous.version !== version))
      return null;
    if (previous) continue;
    known.set(cause, trial);
    const rows = history.get(proposition) ?? [];
    rows.push(trial);
    history.set(proposition, rows);
  }
  return history;
}

/** The archive remains outside the private output. Keep only first receipts of unique trials. */
export function trialHistory({ archive, outlook, values }: VillageRiskContext) {
  const checked = parseVillageArchive(archive);
  if (!checked.ok) return null;
  const projection = projectVillageArchive(checked.value, {
    observer: { kind: "RESIDENT", resident: values.resident },
    at: outlook.at,
  });
  if (!projection.ok) return null;
  const trials: Trial[] = [];
  for (const copy of projection.value.news) {
    const trial = observed(copy);
    if (trial) trials.push(trial);
  }
  return byTopic(trials);
}

function binary({ outcomes }: Row) {
  return (
    outcomes.length === 2 && outcomes[0]?.reason === "REFUSED" && outcomes[1]?.reason === "SUCCESS"
  );
}

function question(row: Row, { waiting }: Policy) {
  if (row.source === "WAIT") return waiting && { ...waiting, prior: null };
  const gate = row.expectations[0];
  if (!gate || gate.basis !== "FREQUENCY" || row.expectations.length !== 1) return null;
  if (!binary(row)) return null;
  return { proposition: gate.proposition, version: gate.version, prior: gate.probability };
}

function learn(row: Row, policy: Policy, history: History): Estimate | null {
  const query = question(row, policy);
  if (!query) return null;
  const { proposition, version, prior } = query;
  const limit = 1 + div(15 * policy.intelligence, BP_SCALE);
  const trials = (history.get(proposition) ?? []).slice(-limit).reverse();
  const attempts = trials.map((trial) => trial.cause);
  const successes = trials.filter((trial) => trial.version === version).length;
  const probability = trials.length ? div(BP_SCALE * (successes + 1), trials.length + 2) : prior;
  if (probability === null) return null;
  return { proposition, version, prior, probability, successes, attempts };
}

function branches(row: Row, waiting: Policy["waiting"], estimate: Estimate | null): Branch[] {
  const base = row.score ?? 0;
  if (!estimate) {
    if (row.outcomes.length) return row.outcomes.map((branch) => ({ ...branch }));
    return [{ step: 0, reason: "BASELINE", probability: BP_SCALE, value: base }];
  }
  const { probability } = estimate;
  if (row.source === "WAIT" && waiting)
    return [
      {
        step: 0,
        reason: "REFUSED",
        probability: BP_SCALE - probability,
        value: base + waiting.loss,
      },
      { step: 0, reason: "SUCCESS", probability, value: base },
    ];
  return row.outcomes.map((event) => ({
    ...event,
    probability: event.reason === "SUCCESS" ? probability : BP_SCALE - probability,
  }));
}

/** A single uncertain frequency or the cost of waiting can borrow a personal success rate.
 * Preserve the entire correlated distribution of a multi-gate or mental forecast.
 */
export function perceived(row: Row, policy: Policy, history: History) {
  const estimate = learn(row, policy, history);
  return { estimate, events: branches(row, policy.waiting, estimate) };
}
