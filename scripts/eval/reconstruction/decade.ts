/**
 * Finite decade oracle of R14 and ROADMAP E3: A, B, C and D in Vale, E and F7
 * in Porto. Year 1 chooses A's union partner (B, C or D) with weights 4, 3 and
 * 1; year 8 chooses the death of C or D with weights 1 and 3. B is absent from
 * Vale in year 5, so a separation in Vale in year 5 excludes union A-B.
 */
import { candidateOf, contractError, type Attempt } from "./outcome.ts";
import {
  formatRational,
  rational,
  sumRationals,
  totalVariation,
  type Rational,
} from "./rational.ts";

/** A's union partner in year 1. */
export type UnionPair = "AB" | "AC" | "AD";

/** Person who dies in year 8. */
export type DeathPerson = "C" | "D";

/** Label of the free pair: union partner followed by the deceased person. */
export type DecadeLabel = "BC" | "BD" | "CC" | "CD" | "DC" | "DD";

/** Optional public certificates that fix one side of the pair. */
export interface DecadeConstraints {
  readonly unionCertificate?: UnionPair;
  readonly deathCertificate?: DeathPerson;
}

/** One of the six free alternatives of the decade. */
export interface DecadeAlternative {
  readonly label: DecadeLabel;
  readonly union: UnionPair;
  readonly death: DeathPerson;
  readonly unionWeight: number;
  readonly deathWeight: number;
  readonly weight: number;
  readonly valid: boolean;
  readonly reasons: readonly string[];
}

/** Full enumeration of the six alternatives under the given certificates. */
export interface DecadeEnumeration {
  readonly alternatives: readonly DecadeAlternative[];
  readonly support: readonly DecadeLabel[];
  readonly supportCount: number;
  readonly validWeight: number;
  readonly rawTotal: number;
}

const UNION_CHOICES: readonly { readonly pair: UnionPair; readonly weight: number }[] = [
  { pair: "AB", weight: 4 },
  { pair: "AC", weight: 3 },
  { pair: "AD", weight: 1 },
];

const DEATH_CHOICES: readonly { readonly person: DeathPerson; readonly weight: number }[] = [
  { person: "C", weight: 1 },
  { person: "D", weight: 3 },
];

const BASE_CONSTRAINTS = [
  "unique-union-year1",
  "separation-year5",
  "separation-requires-both-present-in-Vale",
  "B-absent-from-Vale-year5",
] as const;

const DECADE_LABELS: readonly DecadeLabel[] = ["BC", "BD", "CC", "CD", "DC", "DD"];

function unionPartner(pair: UnionPair): "B" | "C" | "D" {
  if (pair === "AB") return "B";
  return pair === "AC" ? "C" : "D";
}

function labelFor(pair: UnionPair, death: DeathPerson): DecadeLabel {
  return `${unionPartner(pair)}${death}` as DecadeLabel;
}

function maxValidWeight(): number {
  return UNION_CHOICES.reduce((sum, choice) => sum + choice.weight, 0);
}

function zeroMasses(): Record<DecadeLabel, Rational> {
  return {
    BC: rational(0n, 1n),
    BD: rational(0n, 1n),
    CC: rational(0n, 1n),
    CD: rational(0n, 1n),
    DC: rational(0n, 1n),
    DD: rational(0n, 1n),
  };
}

function alternativeValid(
  pair: UnionPair,
  death: DeathPerson,
  constraints: DecadeConstraints,
): readonly string[] {
  const reasons: string[] = [];
  if (constraints.unionCertificate !== undefined && constraints.unionCertificate !== pair) {
    reasons.push(`union certificate requires A-${unionPartner(constraints.unionCertificate)}`);
  }
  if (constraints.deathCertificate !== undefined && constraints.deathCertificate !== death) {
    reasons.push(`death certificate requires ${constraints.deathCertificate}`);
  }
  if (pair === "AB") {
    reasons.push("B absent from Vale in year 5; separation requires both present in Vale");
  }
  return reasons;
}

/** Enumerates the six union × death alternatives and their validity. */
export function enumerateDecade(constraints: DecadeConstraints = {}): DecadeEnumeration {
  const alternatives: DecadeAlternative[] = [];
  for (const union of UNION_CHOICES) {
    for (const death of DEATH_CHOICES) {
      const reasons = alternativeValid(union.pair, death.person, constraints);
      alternatives.push({
        label: labelFor(union.pair, death.person),
        union: union.pair,
        death: death.person,
        unionWeight: union.weight,
        deathWeight: death.weight,
        weight: union.weight * death.weight,
        valid: reasons.length === 0,
        reasons,
      });
    }
  }
  const valid = alternatives.filter((alternative) => alternative.valid);
  const rawTotal = alternatives.reduce((sum, alternative) => sum + alternative.weight, 0);
  return {
    alternatives,
    support: valid.map((alternative) => alternative.label),
    supportCount: valid.length,
    validWeight: valid.reduce((sum, alternative) => sum + alternative.weight, 0),
    rawTotal,
  };
}

/** Raw masses over the 32 unconstrained parts. */
export function decadeRawMasses(
  constraints: DecadeConstraints = {},
): Record<DecadeLabel, Rational> {
  const enumeration = enumerateDecade(constraints);
  const masses = zeroMasses();
  for (const alternative of enumeration.alternatives) {
    masses[alternative.label] = rational(BigInt(alternative.weight), BigInt(enumeration.rawTotal));
  }
  return masses;
}

/** Conditioned masses over the valid support; zero when the support is empty. */
export function decadeConditionedMasses(
  constraints: DecadeConstraints = {},
): Record<DecadeLabel, Rational> {
  const enumeration = enumerateDecade(constraints);
  const masses = zeroMasses();
  if (enumeration.validWeight === 0) return masses;
  for (const alternative of enumeration.alternatives) {
    if (alternative.valid) {
      masses[alternative.label] = rational(
        BigInt(alternative.weight),
        BigInt(enumeration.validWeight),
      );
    }
  }
  return masses;
}

/** Distribution used to select among valid histories. */
export type DecadePolicy = "proportional" | "uniform" | "always-modal";

/** Distribution over the four valid labels induced by a selection policy. */
export function decadePolicyMasses(policy: DecadePolicy): Record<DecadeLabel, Rational> {
  const masses = zeroMasses();
  const target = decadeConditionedMasses();
  const support = enumerateDecade().support;
  if (policy === "proportional") return target;
  if (policy === "uniform") {
    for (const label of support) {
      masses[label] = rational(1n, BigInt(support.length));
    }
    return masses;
  }
  const modal = support.reduce((best, label) =>
    target[label].numerator * target[best].denominator >
    target[best].numerator * target[label].denominator
      ? label
      : best,
  );
  masses[modal] = rational(1n, 1n);
  return masses;
}

/** Total variation distance between a policy and the proportional target. */
export function decadeTotalVariation(policy: DecadePolicy): Rational {
  return totalVariation(decadePolicyMasses(policy), decadeConditionedMasses());
}

/** Probability that two independent correct samples coincide (sum of p²). */
export function decadeSampleCollision(): Rational {
  const target = decadeConditionedMasses();
  return sumRationals(
    DECADE_LABELS.map((label) => {
      const mass = target[label];
      return rational(mass.numerator * mass.numerator, mass.denominator * mass.denominator);
    }),
  );
}

function certificateId(constraints: DecadeConstraints): string | undefined {
  return constraints.unionCertificate === undefined
    ? undefined
    : `union-certificate:${constraints.unionCertificate}`;
}

function certificatePair(active: ReadonlySet<string>): UnionPair | undefined {
  for (const id of active) {
    if (id.startsWith("union-certificate:")) {
      return id.slice("union-certificate:".length) as UnionPair;
    }
  }
  return undefined;
}

function constraintsSatisfiable(active: ReadonlySet<string>): boolean {
  if (!active.has("separation-year5")) return true;
  const unique = active.has("unique-union-year1");
  const presence = active.has("separation-requires-both-present-in-Vale");
  const bAbsent = active.has("B-absent-from-Vale-year5");
  const pair = certificatePair(active);
  const partnerIsPresent = (partner: "B" | "C" | "D"): boolean => partner !== "B" || !bAbsent;
  if (!unique) return true;
  if (pair !== undefined) {
    return !presence || partnerIsPresent(unionPartner(pair));
  }
  return ["B", "C", "D"].some(
    (partner) => !presence || partnerIsPresent(partner as "B" | "C" | "D"),
  );
}

function constraintOrder(id: string): number {
  if (id.startsWith("union-certificate:")) return -1;
  return BASE_CONSTRAINTS.indexOf(id as (typeof BASE_CONSTRAINTS)[number]);
}

function activeConstraints(constraints: DecadeConstraints): Set<string> {
  const active = new Set<string>(BASE_CONSTRAINTS);
  const certificate = certificateId(constraints);
  if (certificate !== undefined) active.add(certificate);
  return active;
}

/** Minimal conflict core of an empty support, or empty when satisfiable. */
export function minimalDecadeCore(constraints: DecadeConstraints): readonly string[] {
  const active = activeConstraints(constraints);
  if (constraintsSatisfiable(active)) return [];
  const core = new Set(active);
  for (const id of [...active].sort((a, b) => constraintOrder(a) - constraintOrder(b))) {
    const trial = new Set(core);
    trial.delete(id);
    if (!constraintsSatisfiable(trial)) core.delete(id);
  }
  return [...core].sort((a, b) => constraintOrder(a) - constraintOrder(b));
}

/** Evidence that removing any single member of the core restores satisfiability. */
export interface MinimalCoreCheck {
  readonly core: readonly string[];
  readonly minimal: boolean;
  readonly removals: readonly { readonly removed: string; readonly satisfiable: boolean }[];
}

/** Checks the minimal core by deletion. */
export function verifyMinimalDecadeCore(constraints: DecadeConstraints): MinimalCoreCheck {
  const core = minimalDecadeCore(constraints);
  const removals = core.map((removed) => {
    const trial = new Set(core);
    trial.delete(removed);
    return { removed, satisfiable: constraintsSatisfiable(trial) };
  });
  return { core, minimal: removals.every((removal) => removal.satisfiable), removals };
}

/** One year of the complete witness history. */
export interface DecadeYearRecord {
  readonly year: number;
  readonly populationVale: number;
  readonly events: readonly string[];
}

/** Complete ten-year witness; never a partial interval. */
export interface DecadeCandidate {
  readonly label: DecadeLabel;
  readonly union: UnionPair;
  readonly death: DeathPerson;
  readonly years: readonly DecadeYearRecord[];
  readonly finalVale: number;
  readonly finalBoth: number;
}

const POPULATION_BY_YEAR: readonly number[] = [4, 4, 5, 4, 4, 4, 5, 5, 4, 4, 4];

function eventsByYear(pair: UnionPair, death: DeathPerson): readonly (readonly string[])[] {
  const partner = unionPartner(pair);
  return [
    ["foundation:Vale=A,B,C,D;Porto=E;F7=E"],
    [`union:A-${partner}`],
    ["birth:N"],
    ["departure:B:Vale->Porto"],
    ["seen:B:Porto", "transfer:F7:E->B"],
    [`separation:A-${partner}`],
    ["return:B:Porto->Vale", "F7:follows:B"],
    [],
    [`death:${death}`],
    [],
    [],
  ];
}

function buildDecadeCandidate(pair: UnionPair, death: DeathPerson): DecadeCandidate {
  const events = eventsByYear(pair, death);
  return {
    label: labelFor(pair, death),
    union: pair,
    death,
    years: POPULATION_BY_YEAR.map((populationVale, year) => ({
      year,
      populationVale,
      events: events[year] ?? [],
    })),
    finalVale: 4,
    finalBoth: 5,
  };
}

/** Decade reconstruction attempt with a budget over the six alternatives. */
export function attemptDecade(
  constraints: DecadeConstraints,
  budget: number,
): Attempt<DecadeCandidate> {
  const validUnion =
    constraints.unionCertificate === undefined ||
    UNION_CHOICES.some((choice) => choice.pair === constraints.unionCertificate);
  const validDeath =
    constraints.deathCertificate === undefined ||
    DEATH_CHOICES.some((choice) => choice.person === constraints.deathCertificate);
  if (!validUnion || !validDeath) {
    return contractError("INVALID_CERTIFICATE", "certificado de década desconhecido");
  }
  if (!Number.isInteger(budget) || budget < 0) {
    return contractError("INVALID_BUDGET", "orçamento de tentativas inválido");
  }
  const enumeration = enumerateDecade(constraints);
  const scanned = enumeration.alternatives.slice(
    0,
    Math.min(budget, enumeration.alternatives.length),
  );
  for (const alternative of scanned) {
    if (alternative.valid) {
      return {
        kind: "valid-candidate",
        published: true,
        candidate: buildDecadeCandidate(alternative.union, alternative.death),
      };
    }
  }
  if (scanned.length < enumeration.alternatives.length) {
    return { kind: "inconclusive", published: false, explored: scanned.length, budget };
  }
  return {
    kind: "proved-impossible",
    published: false,
    core: minimalDecadeCore(constraints),
  };
}

/** Textual form of the free conditioned table for reports. */
export function decadeConditionedMassStrings(
  constraints: DecadeConstraints = {},
): Record<DecadeLabel, string> {
  const masses = decadeConditionedMasses(constraints);
  return {
    BC: formatRational(masses.BC),
    BD: formatRational(masses.BD),
    CC: formatRational(masses.CC),
    CD: formatRational(masses.CD),
    DC: formatRational(masses.DC),
    DD: formatRational(masses.DD),
  };
}

/** Total weight of the unconstrained union and death draws. */
export const DECADE_RAW_TOTAL =
  maxValidWeight() * DEATH_CHOICES.reduce((sum, choice) => sum + choice.weight, 0);

export { candidateOf };
