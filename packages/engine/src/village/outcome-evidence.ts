/** Subjective probabilities and contradictions use only reviewed personal evidence. */
import { BP_SCALE, div } from "../domain/math.ts";
import { ok, err, type Result } from "../domain/result.ts";
import type { VillageClaimReview } from "./claims.ts";
import type { InferenceBudget } from "./inference-budget.ts";
import { follow, readPerspective, type Perspective } from "./inference-path.ts";
import type {
  Expectation,
  Failure,
  Gate,
  Request,
  Surprise,
  VillageOutcomeContext,
  VillageOutlook,
} from "./outcome-schema.ts";

/** Cache a single authorized view per proposition. Depth never changes who reads. */
export function privateReader(
  context: VillageOutcomeContext,
  input: Request,
  budget: InferenceBudget,
) {
  const cache = new Map<number, Perspective>();
  return (proposition: number) => {
    const known = cache.get(proposition);
    if (known) return known;
    const person = readPerspective(context, { ...input, proposition }, budget);
    if (!person) return null;
    const future = person.view.alternatives.some((row) =>
      row.evidence.some((cue) => cue.receivedAt > input.at),
    );
    if (future) return null;
    cache.set(proposition, person);
    return person;
  };
}

export type Reader = ReturnType<typeof privateReader>;

function observations(view: VillageClaimReview, version: number) {
  const evidence = view.alternatives.flatMap((row) =>
    row.evidence.map(({ receivedAt, reportedBy }) => ({
      version: row.version,
      receivedAt,
      reportedBy,
    })),
  );
  const supports = evidence.filter((row) => row.version === version).length;
  return { evidence, supports, total: evidence.length, acceptedVersion: view.acceptedVersion };
}

/** Use either perceived frequency or an attributed belief. Neither reads the actual response. */
export function anticipate(read: Reader, gate: Gate, step: number): Result<Expectation, Failure> {
  const { proposition, version, path } = gate;
  const person = read(proposition);
  if (!person) return err("INVALID_VIEW");
  const data = { ...observations(person.view, version), proposition, version, step };
  if (path.length === 0) {
    if (!data.total) return err("NO_CUE");
    const probability = div(data.supports * BP_SCALE, data.total);
    return ok({ ...data, probability, basis: "FREQUENCY", estimates: [] });
  }
  const view = follow(person, path);
  if (!view.ok) return view;
  const { estimates } = view.value;
  const last = estimates.at(-1);
  if (!last || estimates.some((row) => row.version === null)) return err("UNCERTAIN");
  const probability = last.version === version ? last.confidence : 0;
  return ok({ ...data, probability, basis: "MIND", estimates });
}

function contradiction(view: VillageClaimReview, prior: VillageOutlook, expected: number) {
  const observed = view.acceptedVersion;
  if (observed === null || observed === expected) return null;
  const winning = view.alternatives.find((row) => row.version === observed);
  const fresh = winning?.evidence.some((row) => row.receivedAt > prior.at);
  // The first contrary claim may have caused doubt. Only the new review confirms a change.
  return fresh ? { expected, observed, at: view.cut } : null;
}

/** An error needs a previous positive, accepted prediction and a new conflicting receipt. */
export function surprises(read: Reader, prior: VillageOutlook | undefined) {
  const errors: Surprise[] = [];
  if (!prior) return errors;
  const previous = prior.options.flatMap(({ source, id, expectations }) =>
    expectations.map((row) => ({ ...row, source, id })),
  );
  for (const { source, id, step, version, acceptedVersion, proposition, probability } of previous) {
    if (version !== acceptedVersion || probability === 0) continue;
    const person = read(proposition);
    if (!person) return null;
    const change = contradiction(person.view, prior, version);
    if (change) errors.push({ source, id, step, proposition, ...change });
  }
  return errors;
}
