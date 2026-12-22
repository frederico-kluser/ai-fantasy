/** Private village claim review (PSI-02, ADR 0052). */
import { z } from "zod";

import { BP_MAX, BIPOLAR_MIN, type Bp } from "../domain/bp.ts";
import { err, ok, type Result } from "../domain/result.ts";
import type { ArchiveAuthor, ArchiveNewsId } from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import { claimAddress, claimHistory, signalsAt, type PrivateAssertion } from "./claim-history.ts";
import { reviewSignals } from "./claim-review.ts";
import {
  prepareEpisodeRevision,
  type EpisodeRevision,
  type VillageEpisodeError,
} from "./episodes.ts";
import type { ResidentId, VillageFactId } from "./ids.ts";
import { instantSchema } from "./schema.ts";

const id = z.int().min(0);
const question = z.strictObject({
  resident: id,
  proposition: id.positive(),
  at: instantSchema.refine((instant) => instant >= 0),
});
const row = z.strictObject({
  news: id,
  resident: id,
  proposition: id.positive(),
  action: z.enum(["OBSERVE", "REPORT", "RETRACT", "CORRECT"]),
  cue: z.enum(["SELF", "UNKNOWN", "SPEAKER", "CITED"]),
  target: id.nullable(),
  trust: z.int().min(BIPOLAR_MIN).max(BP_MAX),
  diagnosis: z.enum(["OBSERVATION", "RUMOR", "LIE", "MISTAKE"]),
});
const documentSchema = z.strictObject({ formatVersion: z.literal(1), claims: z.array(row) });

/** One versioned claim annotation per personal delivery in the archive. */
export type VillageClaimRecord = Readonly<z.output<typeof row>>;

/** Technical lineage for the evaluator alone. Never passed to the voter. */
export interface VillageClaimDiagnostic {
  readonly news: ArchiveNewsId;
  readonly root: ArchiveNewsId;
  readonly occurrence: VillageFactId;
  readonly source: ResidentId;
  readonly author: ArchiveAuthor;
  readonly diagnosis: VillageClaimRecord["diagnosis"];
}

/** A remembered piece of evidence. An unknown origin is a single uncertain contribution. */
export interface VillageClaimEvidence {
  readonly channel: "OBSERVATION" | "REPORT";
  readonly origin: ResidentId | null;
  readonly reportedBy: ResidentId | null;
  readonly receivedAt: Instant;
  readonly strength: Bp;
}

/** One declared account with a sum of private support points. */
export interface VillageClaimAlternative {
  readonly version: number;
  readonly support: number;
  readonly evidence: readonly VillageClaimEvidence[];
}

/** A reason and a confidence trace, restricted to the person's own retained evidence. */
export interface VillageClaimReview {
  readonly projectionVersion: 1;
  readonly resident: number;
  readonly proposition: number;
  readonly cut: Instant;
  readonly standing: "DOUBT" | "ACCEPTED";
  readonly reason: "CLEAR" | "TIE" | "NO_EVIDENCE" | "WEAK" | "NARROW_LEAD" | "TOO_MANY_SOURCES";
  readonly acceptedVersion: number | null;
  readonly alternatives: readonly VillageClaimAlternative[];
}

/** Refusals omit references to other people's records. */
export type VillageClaimError = VillageEpisodeError | { readonly code: "INVALID_CLAIMS" };

/** Coordinator-side index. Only the result of a scoped read goes to the resident. */
export interface VillageClaimIndex {
  readonly diagnostics: readonly VillageClaimDiagnostic[];
  /** Coordinator-only times of personal deliveries and linked withdrawals through the cut. */
  readonly revisionTimes: (request: unknown) => Result<readonly Instant[], VillageClaimError>;
  readonly read: (request: unknown) => Result<VillageClaimReview, VillageClaimError>;
}

function rememberedCuts(revision: EpisodeRevision, rows: readonly PrivateAssertion[], at: Instant) {
  const times = new Set<Instant>();
  for (const row of rows) {
    if (row.at > at) break;
    const copy = revision.recall(row.receipt, row.at);
    if (!copy || copy.version === null || !copy.details.length) continue;
    times.add(row.at);
    if (row.withdrawnAt !== undefined && row.withdrawnAt <= at) times.add(row.withdrawnAt);
  }
  return [...times].sort((a, b) => a - b);
}

/** Validate a revision and rebuild its private evidence and diagnostic origins. */
export function indexVillageClaims(
  archive: unknown,
  document: unknown,
  impressions?: unknown,
): Result<VillageClaimIndex, VillageClaimError> {
  const revision = prepareEpisodeRevision(archive, impressions);
  if (!revision.ok) return revision;
  const parsed = documentSchema.safeParse(document);
  if (!parsed.success) return err({ code: "INVALID_CLAIMS" });
  const history = claimHistory(revision.value, parsed.data.claims);
  if (history === null) return err({ code: "INVALID_CLAIMS" });
  return ok({
    diagnostics: history.diagnostics,
    revisionTimes(request: unknown) {
      const input = question.safeParse(request);
      if (!input.success) return err({ code: "INVALID_READ" });
      const { resident, proposition, at } = input.data;
      const statements = history.topics.get(claimAddress(resident, proposition)) ?? [];
      return ok(rememberedCuts(revision.value, statements, at));
    },
    read(request: unknown) {
      const input = question.safeParse(request);
      if (!input.success) return err({ code: "INVALID_READ" });
      const { resident, proposition, at } = input.data;
      const statements = history.topics.get(claimAddress(resident, proposition)) ?? [];
      const signals = signalsAt(revision.value, statements, at);
      return ok({
        projectionVersion: 1,
        resident,
        proposition,
        cut: at,
        ...reviewSignals(signals),
      });
    },
  });
}
