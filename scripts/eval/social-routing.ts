/** Candidate routes for evaluating synthetic observations. They are outside the engine. */

export const SOCIAL_ROUTING_VERSION = "1";
export const MINIMUM_SUPPORT = 20;
export const MINIMUM_ACCURACY_BP = 9000;

const SCALE = 10_000;
const MAX_OBSERVATIONS = 1_000_000;
const BOUNDARY =
  /^(?:por favor,? )?(?:peco que )?(?:nao me toque|nao toque no meu braco|nao quero abraco hoje|fique longe de mim|de dois passos para tras)(?:,? por favor)?[.!]?$/u;

export const SOCIAL_ATTITUDES = ["apoio", "mediacao", "limite", "hostilidade", "outro"] as const;
export type SocialAttitude = (typeof SOCIAL_ATTITUDES)[number];

const PATTERNS: Readonly<Record<SocialAttitude, RegExp>> = {
  apoio: /(?:oferece|posso ajudar|quer que eu fique|quer ajuda)/u,
  mediacao: /(?:um de cada vez|ouvir cada um|ouvir voces|propoe ouvir|organizar o que cada)/u,
  limite:
    /(?:nao me toque|nao toque no meu|fique longe de mim|distancia de mim|espaco entre nos|nao quero abraco|passos? para tras)/u,
  hostilidade: /(?:desprezo|insulto|acusa diretamente|ameaca)/u,
  outro: /(?:hesita|silencio|so (?:ouve|percebe)|apenas a expressao|pausa breve)/u,
};

export interface EvidenceStats {
  readonly correct: number;
  readonly observed: number;
}

export interface SocialRoutingInput {
  readonly utterance: string;
  readonly evidence: "classified" | "partial";
  readonly allowPaid: boolean;
  readonly stats?: EvidenceStats;
  /** Candidate tables require independent confirmation beyond calibration. */
  readonly tableApproved?: boolean;
}

export type SocialRoute =
  | { readonly route: "exact"; readonly explicitBoundary: true }
  | { readonly route: "table"; readonly attitude: SocialAttitude; readonly probabilityBp: number }
  | { readonly route: "consult"; readonly reason: "insufficient_sample" | "uncertain" }
  | { readonly route: "abstain"; readonly reason: "unobserved" | "budget" };

/** Beta(1,1) estimate of accuracy in an observed bin, rounded down to basis points. */
export function smoothedEvidence(correct: number, observed: number): number | null {
  if (!Number.isSafeInteger(correct) || !Number.isSafeInteger(observed)) return null;
  if (observed <= 0 || observed > MAX_OBSERVATIONS || correct < 0 || correct > observed)
    return null;
  return Math.floor((SCALE * (correct + 1)) / (observed + 2));
}

function normalize(utterance: string): string {
  return utterance.toLowerCase().normalize("NFD").replace(/\p{M}/gu, "").trim();
}

/** Matches only known complete utterances, including a single attributed quote. */
export function exactBoundary(utterance: string): boolean {
  const quotes = Array.from(utterance.matchAll(/[“"]([^”"]+)[”"]/gu));
  if (quotes.length > 1) return false;
  return BOUNDARY.test(normalize(quotes[0]?.[1] ?? utterance));
}

/** One positive cue class or an ambiguous mixture of several classes. */
export function attitudeCue(utterance: string): SocialAttitude | null {
  const clue = normalize(utterance);
  const matches = SOCIAL_ATTITUDES.filter((attitude) => PATTERNS[attitude].test(clue));
  return matches.length === 1 ? (matches[0] ?? null) : null;
}

function tableRoute(
  input: SocialRoutingInput,
  { correct, observed }: EvidenceStats,
): SocialRoute | null {
  const estimate = smoothedEvidence(correct, observed);
  const attitude = attitudeCue(input.utterance);
  if (
    input.tableApproved &&
    observed >= MINIMUM_SUPPORT &&
    estimate !== null &&
    estimate >= MINIMUM_ACCURACY_BP &&
    attitude !== null
  ) {
    return { route: "table", attitude, probabilityBp: estimate };
  }
  return null;
}

/** Evaluates routing using only pre-call cues and previously measured frequencies. */
export function proposeSocialRoute(input: SocialRoutingInput): SocialRoute {
  if (input.evidence === "partial") return { route: "abstain", reason: "unobserved" };
  if (exactBoundary(input.utterance)) return { route: "exact", explicitBoundary: true };
  const stats = input.stats ?? { correct: 0, observed: 0 };
  const table = tableRoute(input, stats);
  if (table !== null) return table;
  if (!input.allowPaid) return { route: "abstain", reason: "budget" };
  const reason = stats.observed >= MINIMUM_SUPPORT ? "uncertain" : "insufficient_sample";
  return { route: "consult", reason };
}
