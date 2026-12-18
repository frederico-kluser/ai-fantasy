/** Private evidence for up to two versions of the same episode. */
import { toBp, type Bp } from "../domain/bp.ts";
import type { CharacterId, FactId } from "../domain/ids.ts";
import { div } from "../domain/math.ts";
import { canonicalize } from "../session/canonical.ts";

const MAX_VERSIONS = 2;
const MAX_SOURCES = 4;
const MIN_STRENGTH = 3000;
const MIN_LEAD = 1000;

/** The heard account and its lineage. Null groups reports with an unknown origin. */
export interface ClaimEvidence {
  readonly origin: CharacterId | null;
  readonly version: FactId;
  readonly heardFrom: CharacterId;
  readonly heardAt: FactId;
  readonly offenders: readonly CharacterId[];
  readonly strength: Bp;
}

export interface Belief {
  readonly evidence: readonly ClaimEvidence[];
  readonly standing: "DOUBT" | "ACCEPTED";
  readonly offenders: readonly CharacterId[];
  readonly strength: Bp;
}

function originOrder(left: ClaimEvidence, right: ClaimEvidence): number {
  return (left.origin ?? -1) - (right.origin ?? -1);
}

function choiceOrder(left: ClaimEvidence, right: ClaimEvidence): number {
  return (
    right.version - left.version ||
    right.strength - left.strength ||
    left.heardFrom - right.heardFrom ||
    left.heardAt - right.heardAt
  );
}

function replaceOrigin(known: readonly ClaimEvidence[], next: ClaimEvidence): ClaimEvidence[] {
  const previous = known.find((claim) => claim.origin === next.origin);
  if (previous !== undefined && choiceOrder(previous, next) <= 0) return [...known];
  return [...known.filter((claim) => claim.origin !== next.origin), next];
}

function currentSupport(claim: ClaimEvidence, newest: FactId): number {
  const discount = Math.min(1600, 100 * div(newest - claim.heardAt, 8));
  return Math.max(0, claim.strength - discount);
}

function groupAccounts(evidence: readonly ClaimEvidence[], newest: FactId) {
  return [...Map.groupBy(evidence, ({ offenders }) => canonicalize(offenders))].map(
    ([key, alternatives]) => {
      const ordered = [...alternatives]
        .sort((a, b) => currentSupport(b, newest) - currentSupport(a, newest) || originOrder(a, b))
        .slice(0, MAX_SOURCES);
      return {
        key,
        evidence: ordered,
        total: ordered.reduce((sum, entry) => sum + currentSupport(entry, newest), 0),
      };
    },
  );
}

/** Accepts a clear lead and keeps the other supported version private. */
export function mergeClaim(known: readonly ClaimEvidence[], next: ClaimEvidence): Belief {
  const newest = known.reduce(
    (top, claim) => (claim.heardAt > top ? claim.heardAt : top),
    next.heardAt,
  );
  const ranked = groupAccounts(replaceOrigin(known, next), newest)
    .sort((a, b) => b.total - a.total || (a.key < b.key ? -1 : Number(a.key !== b.key)))
    .slice(0, MAX_VERSIONS);
  const best = ranked[0];
  const rank = best?.total ?? 0;
  const lead = rank - (ranked[1]?.total ?? 0);
  return {
    evidence: ranked.flatMap((account) => account.evidence).sort(originOrder),
    standing: rank >= MIN_STRENGTH && lead >= MIN_LEAD ? "ACCEPTED" : "DOUBT",
    offenders: best?.evidence[0]?.offenders ?? [],
    strength: toBp(rank),
  };
}
