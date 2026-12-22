/**
 * Private village episodes (PSI-01). The coordinator selects the reader and
 * the cut. A decision receives only that history, never the index or archive.
 */
import { z } from "zod";

import { BP_MAX, toBp, type Bp } from "../domain/bp.ts";
import { div, mulBp } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { initialFidelity } from "../memory/copy.ts";
import { projectVillageArchive } from "./archive-projection.ts";
import { archiveAlias, compareArchiveNumbers, perceptibleField } from "./archive-shared.ts";
import { archiveProjectionSchema, parseVillageArchive } from "./archive-schema.ts";
import type {
  ArchiveAlias,
  ArchiveAttribute,
  ArchiveFactKind,
  ArchiveNews,
  ArchiveNewsId,
  ArchiveOrigin,
  ArchivePerspective,
  ArchiveReader,
  ArchiveReadRequest,
  VillageArchive,
} from "./archive-types.ts";
import { SECONDS_PER_DAY, type Instant } from "./calendar.ts";
import type { ResidentId } from "./ids.ts";
import { instantSchema } from "./schema.ts";

/** Minimal details of a private claim, without a link back to the source. */
export interface VillageEpisodeDetail {
  readonly attribute: ArchiveAttribute;
  readonly value: number;
}

/** A private impression at the authorized cut. PSI-02 evaluates claims separately. */
export interface VillageMemoryEpisode {
  readonly kind: "MEMORY";
  readonly alias: ArchiveAlias;
  readonly receivedAt: Instant;
  readonly perspective: ArchivePerspective;
  readonly importance: Bp;
  readonly fidelity: Bp;
  readonly acceptance: "UNASSESSED";
  readonly reportedBy: ResidentId | null;
  readonly version: number | null;
  readonly details: readonly VillageEpisodeDetail[];
}

/** A field-authorized fact for an archivist, without private receipts. */
export interface VillageHistoricalFact {
  readonly kind: "FACT";
  readonly alias: ArchiveAlias;
  readonly occurrence: ArchiveFactKind;
  readonly occurredAt: Instant;
  readonly details: readonly (VillageEpisodeDetail & { readonly origin: ArchiveOrigin })[];
}

/** A versioned projection. Aliases are local to this observer and this cut. */
export interface VillageEpisodeHistory {
  readonly projectionVersion: 1;
  readonly observer: ArchiveReader;
  readonly cut: Instant;
  readonly entries: readonly (VillageMemoryEpisode | VillageHistoricalFact)[];
}

/** Public failure codes never contain references to other people's histories. */
export interface VillageEpisodeError {
  readonly code: "INVALID_ARCHIVE" | "INVALID_IMPRESSIONS" | "INVALID_READ";
}

/** Rebuildable coordinator-side index over a single validated archive revision. */
export interface VillageEpisodeIndex {
  /** Validates an archive read request before projecting either kind of reader. */
  readonly read: (request: unknown) => Result<VillageEpisodeHistory, VillageEpisodeError>;
}

const requestSchema = z.strictObject({
  observer: archiveProjectionSchema.shape.observer,
  at: instantSchema.refine((at) => at >= 0),
});

// Synthetic calibration for the village only. See docs/engineering/village-episodes.md.
const DETAIL_THRESHOLD = 3000;
/** Private name retention threshold, shared by the two perception stages. */
export const NAME_THRESHOLD = 5000;
const MAX_HALF_LIFE_DAYS = 3650;

const impressionsSchema = z.strictObject({
  formatVersion: z.literal(1),
  impressions: z.array(
    z.strictObject({
      news: z.int().min(0),
      resident: z.int().min(0),
      importance: z.int().min(0).max(BP_MAX),
      reportedBy: z.int().min(0).nullable(),
    }),
  ),
});

interface PersonalImpression {
  readonly importance: Bp;
  readonly reportedBy: ResidentId | null;
}

interface Episode extends PersonalImpression {
  readonly news: ArchiveNews;
  readonly peak: Bp;
}

type PrivateEpisodes = ReadonlyMap<ResidentId, readonly Episode[]>;

function immediateTeller(archive: VillageArchive, news: ArchiveNews): ResidentId | null {
  const parent = news.lineage.parent;
  if (parent === null) return null;
  return archive.news[parent]?.receipt.resident ?? null;
}

function impressionsOf(
  archive: VillageArchive,
  raw: unknown,
): ReadonlyMap<number, PersonalImpression> | null {
  const parsed = impressionsSchema.safeParse(raw);
  if (!parsed.success) return null;
  const result = new Map<number, PersonalImpression>();
  for (const line of parsed.data.impressions) {
    const news = archive.news[line.news];
    if (news?.receipt.resident !== line.resident || result.has(line.news)) return null;
    const reportedBy = line.reportedBy === null ? null : immediateTeller(archive, news);
    if (line.reportedBy !== reportedBy) return null;
    result.set(line.news, { importance: toBp(line.importance), reportedBy });
  }
  return result;
}

/** Read from the original receipt, with a guard before adding a potentially huge elapsed time. */
function fidelityAt(episode: Episode, at: Instant): Bp {
  const elapsed = at - episode.news.receipt.receivedAt;
  const halfLife = (1 + mulBp(MAX_HALF_LIFE_DAYS - 1, episode.importance)) * SECONDS_PER_DAY;
  const numerator = episode.peak * halfLife;
  // At this age the integer quotient is already zero. Otherwise both operands are safe.
  if (elapsed >= numerator) return toBp(0);
  return toBp(div(numerator, halfLife + elapsed));
}

function receiptFidelity(news: ArchiveNews, earlier: readonly Episode[]): Bp {
  const { parent } = news.lineage;
  const { perspective } = news.perception;
  if (parent === null && perspective !== "TOLD") return initialFidelity({ perspective });
  const source = parent === null ? undefined : earlier[parent];
  if (source === undefined) return toBp(0);
  const tellerFidelity = fidelityAt(source, news.receipt.receivedAt);
  return initialFidelity({ perspective: "TOLD", tellerFidelity });
}

function receiptOrder(left: Episode, right: Episode): number {
  return (
    compareArchiveNumbers(left.news.receipt.receivedAt, right.news.receipt.receivedAt) ||
    compareArchiveNumbers(left.news.id, right.news.id)
  );
}

function privateEpisodes(
  archive: VillageArchive,
  impressions: ReadonlyMap<number, PersonalImpression>,
): { readonly byResident: PrivateEpisodes; readonly byReceipt: readonly Episode[] } {
  // Dense news ids let us look up parents before the subsequent time sort.
  // Receipt order can differ from insertion order in reconstructed histories.
  const episodes: Episode[] = [];
  for (const news of archive.news) {
    const personal = impressions.get(news.id) ?? { importance: toBp(0), reportedBy: null };
    episodes.push({ ...personal, news, peak: receiptFidelity(news, episodes) });
  }
  const byResident = new Map<ResidentId, Episode[]>();
  for (const episode of episodes.toSorted(receiptOrder)) {
    const { resident } = episode.news.receipt;
    const bucket = byResident.get(resident);
    if (bucket === undefined) byResident.set(resident, [episode]);
    else bucket.push(episode);
  }
  return { byResident, byReceipt: episodes };
}

function memoryOf(episode: Episode, fidelity: Bp): Omit<VillageMemoryEpisode, "alias"> {
  const { news, importance, reportedBy } = episode;
  // A relay cannot supply a detail that its original witness could not perceive.
  const perspective = news.perception.perspective;
  const detailed = fidelity >= DETAIL_THRESHOLD;
  const details = detailed
    ? news.claims
        .filter((claim) => perceptibleField(perspective, claim.attribute))
        .map(({ attribute, value }) => ({ attribute, value }))
    : [];
  return {
    kind: "MEMORY",
    receivedAt: news.receipt.receivedAt,
    perspective: news.lineage.parent === null ? perspective : "TOLD",
    importance,
    fidelity,
    acceptance: "UNASSESSED",
    reportedBy: fidelity >= NAME_THRESHOLD ? reportedBy : null,
    version: detailed ? news.allegedVersion.version : null,
    details,
  };
}

function memoriesAt(episodes: readonly Episode[], at: Instant): VillageMemoryEpisode[] {
  const entries: VillageMemoryEpisode[] = [];
  for (const episode of episodes) {
    if (episode.news.receipt.receivedAt > at) break;
    const fidelity = fidelityAt(episode, at);
    if (fidelity > 0)
      entries.push({ alias: archiveAlias(entries.length + 1), ...memoryOf(episode, fidelity) });
  }
  return entries;
}

function readAt(
  archive: VillageArchive,
  episodes: PrivateEpisodes,
  request: ArchiveReadRequest,
): Result<VillageEpisodeHistory, VillageEpisodeError> {
  const { observer, at } = request;
  if (observer.kind === "RESIDENT") {
    const entries = memoriesAt(episodes.get(observer.resident) ?? [], at);
    return ok({ projectionVersion: 1, observer, cut: at, entries });
  }
  const projection = projectVillageArchive(archive, request);
  if (!projection.ok) return err({ code: "INVALID_READ" });
  const entries = projection.value.facts.map((fact): VillageHistoricalFact => ({
    kind: "FACT",
    alias: fact.alias,
    occurrence: fact.kind,
    occurredAt: fact.occurredAt,
    details: fact.fields.map(({ attribute, value, origin }) => ({ attribute, value, origin })),
  }));
  return ok({ projectionVersion: 1, observer, cut: at, entries });
}

/** Recover a PSI-01 alias at receipt, before later loss of details can change it. */
function receivedMemory(episodes: PrivateEpisodes, entry: Episode): VillageMemoryEpisode | null {
  const { resident, receivedAt } = entry.news.receipt;
  let position = 0;
  for (const row of episodes.get(resident) ?? []) {
    const fidelity = fidelityAt(row, receivedAt);
    if (!fidelity) continue;
    position += 1;
    if (row === entry) return { alias: archiveAlias(position), ...memoryOf(entry, fidelity) };
  }
  return null;
}

/** A validated coordinator snapshot. Technical ids stay internal to this module and PSI-02. */
export interface EpisodeRevision {
  readonly archive: VillageArchive;
  readonly index: VillageEpisodeIndex;
  /** Resolve one ARQ-01 alias of the same resident and cut without exposing technical ids. */
  readonly original: (
    resident: ResidentId,
    at: Instant,
    alias: ArchiveAlias,
  ) => VillageMemoryEpisode | null;
  readonly recall: (
    receipt: ArchiveNewsId,
    at: Instant,
  ) => Omit<VillageMemoryEpisode, "alias"> | null;
}

/** Reconstruct once. Only the result of a scoped read reaches a decision. */
export function prepareEpisodeRevision(
  archive: unknown,
  impressions: unknown = { formatVersion: 1, impressions: [] },
): Result<EpisodeRevision, VillageEpisodeError> {
  const parsed = parseVillageArchive(archive);
  if (!parsed.ok) return err({ code: "INVALID_ARCHIVE" });
  const observations = impressionsOf(parsed.value, impressions);
  if (observations === null) return err({ code: "INVALID_IMPRESSIONS" });
  const { byResident, byReceipt } = privateEpisodes(parsed.value, observations);
  const index: VillageEpisodeIndex = {
    read(request: unknown) {
      const input = requestSchema.safeParse(request);
      if (!input.success) return err({ code: "INVALID_READ" });
      return readAt(parsed.value, byResident, input.data);
    },
  };
  return ok({
    archive: parsed.value,
    index,
    original(resident: ResidentId, at: Instant, alias: ArchiveAlias) {
      // ARQ-01 orders a resident's visible copies by insertion, PSI-01 by time of receipt.
      let position = 0;
      for (const entry of byReceipt) {
        const receipt = entry.news.receipt;
        if (receipt.resident !== resident || receipt.receivedAt > at) continue;
        position += 1;
        if (position === alias) return receivedMemory(byResident, entry);
      }
      return null;
    },
    recall(receipt: ArchiveNewsId, at: Instant) {
      const episode = byReceipt[receipt];
      if (episode === undefined || episode.news.receipt.receivedAt > at) return null;
      const fidelity = fidelityAt(episode, at);
      return fidelity === 0 ? null : memoryOf(episode, fidelity);
    },
  });
}

/**
 * Opens one revision, validating its archive and optional version-1 impressions
 * ({ news, resident, importance, reportedBy } at receipt). The coordinator
 * retains the index. The resident receives only the history for the chosen cut.
 *
 * @example
 * const index = indexVillageEpisodes(archive);
 * if (index.ok) {
 *   const history = index.value.read({ observer: { kind: "RESIDENT", resident: 7 }, at: 300 });
 *   if (history.ok) villageEpisodeAt(history.value, 1);
 * }
 */
export function indexVillageEpisodes(
  archive: unknown,
  impressions?: unknown,
): Result<VillageEpisodeIndex, VillageEpisodeError> {
  const revision = prepareEpisodeRevision(archive, impressions);
  return revision.ok ? ok(revision.value.index) : revision;
}

/** Resolves only an alias already present in this history. Missing entries are indistinguishable. */
export function villageEpisodeAt(
  history: VillageEpisodeHistory,
  alias: number,
): VillageMemoryEpisode | VillageHistoricalFact | null {
  if (!Number.isSafeInteger(alias) || alias < 1) return null;
  const entry = history.entries[alias - 1];
  return entry?.alias === alias ? entry : null;
}
