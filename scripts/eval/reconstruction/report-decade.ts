/** Builds `decade-cases.json` from the decade oracle. */
import {
  attemptDecade,
  candidateOf,
  decadeConditionedMasses,
  decadePolicyMasses,
  decadeRawMasses,
  decadeSampleCollision,
  decadeTotalVariation,
  enumerateDecade,
  minimalDecadeCore,
  verifyMinimalDecadeCore,
  type DecadeLabel,
} from "./decade.ts";
import { formatRational, type Rational } from "./rational.ts";
import { ORACLE_DATE, ORACLE_TASK, ORACLE_VERSION } from "./reports-common.ts";

function supportedMasses(
  masses: Readonly<Record<DecadeLabel, Rational>>,
  support: readonly DecadeLabel[],
): Record<string, string> {
  const result: Record<string, string> = {};
  for (const label of support) {
    result[label] = formatRational(masses[label]);
  }
  return result;
}

function scenarioRecord(
  constraints: Parameters<typeof enumerateDecade>[0],
): Record<string, unknown> {
  const enumeration = enumerateDecade(constraints);
  return {
    support: enumeration.support,
    supportCount: enumeration.supportCount,
    validWeight: enumeration.validWeight,
    rawTotal: enumeration.rawTotal,
    rawMasses: supportedMasses(decadeRawMasses(constraints), enumeration.support),
    conditionedMasses: supportedMasses(decadeConditionedMasses(constraints), enumeration.support),
  };
}

function domainRecord(): Record<string, unknown> {
  return {
    vale: ["A", "B", "C", "D"],
    porto: ["E"],
    asset: "F7",
    unionWeights: { AB: 4, AC: 3, AD: 1 },
    deathWeights: { C: 1, D: 3 },
    rawTotal: 32,
    birth: "N in year 2",
    absence: "B leaves Vale in year 3 and returns in year 6; absent in year 5",
    separationYear: 5,
  };
}

function freeRecord(): Record<string, unknown> {
  const enumeration = enumerateDecade();
  const witness = candidateOf(attemptDecade({}, 6));
  return {
    alternatives: enumeration.alternatives,
    support: enumeration.support,
    supportCount: enumeration.supportCount,
    validWeight: enumeration.validWeight,
    rawTotal: enumeration.rawTotal,
    rawMasses: supportedMasses(decadeRawMasses(), enumeration.support),
    conditionedMasses: supportedMasses(decadeConditionedMasses(), enumeration.support),
    populationValeByYear: witness?.years.map((year) => year.populationVale) ?? [],
    finalVale: witness?.finalVale ?? 0,
    finalBoth: witness?.finalBoth ?? 5,
  };
}

function scenariosRecord(): Record<string, unknown> {
  const blocked = enumerateDecade({ unionCertificate: "AB" });
  const blockedCheck = verifyMinimalDecadeCore({ unionCertificate: "AB" });
  return {
    free: scenarioRecord({}),
    unionACDeathD: scenarioRecord({ unionCertificate: "AC", deathCertificate: "D" }),
    unionABFixed: {
      support: blocked.support,
      supportCount: blocked.supportCount,
      rawTotal: blocked.rawTotal,
      provedImpossible: blocked.supportCount === 0,
      minimalCore: minimalDecadeCore({ unionCertificate: "AB" }),
      minimal: blockedCheck.minimal,
      removals: blockedCheck.removals,
    },
  };
}

function policiesRecord(): Record<string, unknown> {
  const enumeration = enumerateDecade();
  return {
    target: supportedMasses(decadeConditionedMasses(), enumeration.support),
    uniform: {
      masses: supportedMasses(decadePolicyMasses("uniform"), enumeration.support),
      totalVariation: formatRational(decadeTotalVariation("uniform")),
    },
    alwaysModal: {
      masses: supportedMasses(decadePolicyMasses("always-modal"), enumeration.support),
      totalVariation: formatRational(decadeTotalVariation("always-modal")),
    },
    sampleCollision: formatRational(decadeSampleCollision()),
  };
}

/** Complete decade case report with alternatives, masses and policies. */
export function buildDecadeCasesReport(): Record<string, unknown> {
  return {
    oracle: ORACLE_VERSION,
    task: ORACLE_TASK,
    date: ORACLE_DATE,
    source: "R14 (AI-Fantasy-Pesquisa.md) and ROADMAP E3",
    domain: domainRecord(),
    free: freeRecord(),
    scenarios: scenariosRecord(),
    policies: policiesRecord(),
  };
}
