/** Builds `attempts.json` with the four distinct outcomes of the oracle. */
import {
  BRIDGE30_MARGINS,
  attemptBridge30,
  bridge30ConditionalDay16,
  type BridgeCandidate,
  type BridgeVariant,
} from "./bridge30.ts";
import { attemptDecade, candidateOf, type UnionPair } from "./decade.ts";
import type { Attempt } from "./outcome.ts";
import { formatRational, type Rational } from "./rational.ts";
import { reflectionProbability } from "./reflection.ts";
import { attemptSecondF7Sale, joinAssetWindows } from "./two-cities.ts";
import { ORACLE_DATE, ORACLE_TASK, ORACLE_VERSION } from "./reports-common.ts";

const IMPOSSIBLE_MARGINS = { careTotal: 20, minWorkThroughDay20: 8 };

function recordOutcome(
  request: string,
  outcome: Attempt<unknown>,
  serialize: (candidate: unknown) => unknown,
): Record<string, unknown> {
  const base = { request, kind: outcome.kind, published: outcome.published };
  if (outcome.kind === "valid-candidate") {
    return { ...base, candidate: serialize(outcome.candidate) };
  }
  if (outcome.kind === "proved-impossible") return { ...base, core: outcome.core };
  if (outcome.kind === "inconclusive") {
    return { ...base, explored: outcome.explored, budget: outcome.budget };
  }
  return { ...base, code: outcome.code, detail: outcome.detail };
}

function identityCandidate(candidate: unknown): unknown {
  return candidate;
}

function bridgeCandidate(candidate: unknown): unknown {
  const bridge = candidate as BridgeCandidate;
  return { ...bridge, weightNumerator: bridge.weightNumerator.toString() };
}

function rationalCandidate(candidate: unknown): unknown {
  return formatRational(candidate as Rational);
}

function decadeOutcomes(): readonly Record<string, unknown>[] {
  const free = attemptDecade({}, 6);
  return [
    {
      case: "decade free",
      ...recordOutcome("six fixed alternatives, budget 6", free, identityCandidate),
      witnessLabel: candidateOf(free)?.label,
    },
    {
      case: "decade union A-B fixed",
      ...recordOutcome(
        "six fixed alternatives, budget 6",
        attemptDecade({ unionCertificate: "AB" }, 6),
        identityCandidate,
      ),
    },
    {
      case: "decade union A-B fixed, short budget",
      ...recordOutcome(
        "scan two alternatives, budget 2",
        attemptDecade({ unionCertificate: "AB" }, 2),
        identityCandidate,
      ),
    },
    {
      case: "decade malformed certificate",
      ...recordOutcome(
        "unknown union certificate",
        attemptDecade({ unionCertificate: "AZ" as UnionPair }, 6),
        identityCandidate,
      ),
    },
  ];
}

function bridgeOutcomes(): readonly Record<string, unknown>[] {
  const variant: BridgeVariant = "retraction";
  return [
    {
      case: "bridge standard margins",
      ...recordOutcome(
        "retraction, margins 12/8, budget 10000",
        attemptBridge30(variant, BRIDGE30_MARGINS, 10000),
        bridgeCandidate,
      ),
      day16Conditional: formatRational(bridge30ConditionalDay16(variant)),
    },
    {
      case: "bridge impossible margins",
      ...recordOutcome(
        "no-retraction, margins 20/8, budget 10000",
        attemptBridge30("no-retraction", IMPOSSIBLE_MARGINS, 10000),
        bridgeCandidate,
      ),
    },
    {
      case: "bridge impossible margins, short budget",
      ...recordOutcome(
        "no-retraction, margins 20/8, budget 3",
        attemptBridge30("no-retraction", IMPOSSIBLE_MARGINS, 3),
        bridgeCandidate,
      ),
    },
    {
      case: "bridge malformed margins",
      ...recordOutcome(
        "care total 31",
        attemptBridge30("uniform", { careTotal: 31, minWorkThroughDay20: 8 }, 100),
        bridgeCandidate,
      ),
    },
  ];
}

function reflectionOutcomes(): readonly Record<string, unknown>[] {
  return [
    {
      case: "reflection r/n with permutable days",
      ...recordOutcome(
        "remaining 1 of 2 days",
        reflectionProbability(1n, 2n, true),
        rationalCandidate,
      ),
    },
    {
      case: "reflection r/n with non-permutable days",
      ...recordOutcome(
        "remaining 1 of 2 days, days not permutable",
        reflectionProbability(1n, 2n, false),
        rationalCandidate,
      ),
    },
  ];
}

function assetOutcomes(): readonly Record<string, unknown>[] {
  return [
    {
      case: "F7 second sale",
      ...recordOutcome("E sells F7 again at year 9", attemptSecondF7Sale(), identityCandidate),
    },
    {
      case: "incompatible windows",
      ...recordOutcome(
        "window ending with C, window starting with D",
        joinAssetWindows({ window: "w1", endHolder: "C" }, { window: "w2", startHolder: "D" }),
        identityCandidate,
      ),
    },
    {
      case: "compatible windows",
      ...recordOutcome(
        "window ending with B, window starting with B",
        joinAssetWindows({ window: "w1", endHolder: "B" }, { window: "w2", startHolder: "B" }),
        identityCandidate,
      ),
    },
  ];
}

/** Attempts that distinguish witness, proof, inconclusive exhaustion and contract errors. */
export function buildAttemptsReport(): Record<string, unknown> {
  return {
    oracle: ORACLE_VERSION,
    task: ORACLE_TASK,
    date: ORACLE_DATE,
    publicationRule: "published=true only for a valid-candidate, always the whole interval",
    outcomes: [
      ...decadeOutcomes(),
      ...bridgeOutcomes(),
      ...reflectionOutcomes(),
      ...assetOutcomes(),
    ],
  };
}
