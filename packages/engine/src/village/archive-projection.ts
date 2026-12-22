/**
 * Authorized projections of the village archive (ARQ-01). A projection is a
 * pure read at a memory cut: only fields whose readers include the observer and
 * whose visibility instant has passed enter the result; facts and news copies
 * use contiguous opaque aliases, so gaps, hidden counts and hidden references
 * never leak through ids or metadata. News copies are projected only to their
 * recipient. The result carries the projection schema version.
 */
import { err, ok, type Result } from "../domain/result.ts";
import {
  ARCHIVE_PROJECTION_VERSION,
  type ArchiveAlias,
  type ArchiveError,
  type ArchiveFact,
  type ArchiveField,
  type ArchiveNews,
  type ArchivePerspective,
  type ArchiveProjection,
  type ArchiveReadRequest,
  type ArchiveSubject,
  type ProjectedClaim,
  type ProjectedFact,
  type ProjectedNews,
  type ProjectedSubject,
  type VillageArchive,
} from "./archive-types.ts";
import {
  archiveAlias,
  archiveFailure,
  archiveFactAt,
  archiveReaderAllowed,
  isArchiveInt,
  perceptibleField,
  validArchiveReader,
} from "./archive-shared.ts";

interface VisibleFact {
  readonly fact: ArchiveFact;
  readonly fields: readonly ArchiveField[];
}

interface ProjectionContext {
  readonly archive: VillageArchive;
  readonly request: ArchiveReadRequest;
  readonly factAliases: ReadonlyMap<number, ArchiveAlias>;
  readonly newsAliases: ReadonlyMap<number, ArchiveAlias>;
}

function visibleFieldsOf(fact: ArchiveFact, request: ArchiveReadRequest): ArchiveField[] {
  if (fact.occurredAt > request.at) return [];
  const visible: ArchiveField[] = [];
  for (const field of fact.fields) {
    if (field.visibleAt > request.at) continue;
    // Eligibility to receive a death notice grants no direct knowledge of the event.
    if (field.attribute === "DEATH_NOTICE" && request.observer.kind === "RESIDENT") continue;
    if (!archiveReaderAllowed(field.readers, request.observer)) continue;
    visible.push(field);
  }
  return visible;
}

/** Only the resident's own receipts can establish their access to the speech itself. */
function witnessed(news: readonly ArchiveNews[]) {
  const limits = new Map<number, ArchivePerspective>();
  for (const row of news) {
    if (row.lineage.parent !== null) continue;
    const current = limits.get(row.occurrence);
    if (current === "DIRECT") continue;
    const mode = row.perception.perspective;
    if (!current || mode === "DIRECT" || mode === "FRAGMENT") limits.set(row.occurrence, mode);
  }
  return limits;
}

function visibleFactsOf(
  archive: VillageArchive,
  request: ArchiveReadRequest,
  news: readonly ArchiveNews[],
): VisibleFact[] {
  const visible: VisibleFact[] = [];
  const limits = witnessed(news);
  for (const fact of archive.facts) {
    let fields = visibleFieldsOf(fact, request);
    if (fact.kind === "SPEECH" && request.observer.kind === "RESIDENT") {
      const mode = limits.get(fact.id);
      fields = mode ? fields.filter((field) => perceptibleField(mode, field.attribute)) : [];
    }
    if (fields.length > 0) visible.push({ fact, fields });
  }
  return visible;
}

function factAliasesOf(visible: readonly VisibleFact[]): Map<number, ArchiveAlias> {
  const aliases = new Map<number, ArchiveAlias>();
  for (const [index, entry] of visible.entries()) {
    aliases.set(entry.fact.id, archiveAlias(index + 1));
  }
  return aliases;
}

function newsAliasesOf(visible: readonly ArchiveNews[]): Map<number, ArchiveAlias> {
  const aliases = new Map<number, ArchiveAlias>();
  for (const [index, entry] of visible.entries()) {
    aliases.set(entry.id, archiveAlias(index + 1));
  }
  return aliases;
}

function projectEvent(
  factId: number,
  aliases: ReadonlyMap<number, ArchiveAlias>,
): ProjectedSubject | null {
  const alias = aliases.get(factId);
  return alias === undefined ? null : { kind: "EVENT", alias };
}

function projectSubject(
  subject: ArchiveSubject,
  selfId: number,
  factAliases: ReadonlyMap<number, ArchiveAlias>,
): ProjectedSubject | null {
  if (subject.kind === "SELF") return projectEvent(selfId, factAliases);
  if (subject.kind === "EVENT") return projectEvent(subject.event, factAliases);
  return subject;
}

function projectAlias(
  reference: number | null,
  aliases: ReadonlyMap<number, ArchiveAlias>,
): ArchiveAlias | null {
  if (reference === null) return null;
  return aliases.get(reference) ?? null;
}

function projectAliases(
  references: readonly number[],
  aliases: ReadonlyMap<number, ArchiveAlias>,
): ArchiveAlias[] {
  const projected: ArchiveAlias[] = [];
  for (const reference of references) {
    const alias = aliases.get(reference);
    if (alias !== undefined) projected.push(alias);
  }
  return projected;
}

function projectClaims(
  news: ArchiveNews,
  fact: ArchiveFact,
  request: ArchiveReadRequest,
  factAliases: ReadonlyMap<number, ArchiveAlias>,
): ProjectedClaim[] {
  const claims: ProjectedClaim[] = [];
  for (const claim of news.claims) {
    if (fact.kind === "SPEECH" && !perceptibleField(news.perception.perspective, claim.attribute))
      continue;
    const field = fact.fields.find((item) => item.attribute === claim.attribute);
    if (field === undefined) continue;
    if (!archiveReaderAllowed(field.readers, request.observer)) continue;
    if (field.visibleAt > request.at || claim.visibleAt > request.at) continue;
    claims.push({
      attribute: claim.attribute,
      value: claim.value,
      origin: claim.origin,
      subject: projectSubject(claim.subject, fact.id, factAliases),
      cause: projectAlias(claim.cause, factAliases),
      visibleAt: claim.visibleAt,
    });
  }
  return claims;
}

function projectFact(
  entry: VisibleFact,
  alias: ArchiveAlias,
  factAliases: ReadonlyMap<number, ArchiveAlias>,
): ProjectedFact {
  const { fact, fields } = entry;
  return {
    alias,
    kind: fact.kind,
    occurredAt: fact.occurredAt,
    author: fact.author,
    participants: [...fact.participants],
    generation: fact.generation,
    causes: projectAliases(fact.causes, factAliases),
    fields: fields.map((field) => ({
      attribute: field.attribute,
      value: field.value,
      origin: field.origin,
      subject: projectSubject(field.subject, fact.id, factAliases),
      cause: projectAlias(field.cause, factAliases),
      visibleAt: field.visibleAt,
    })),
  };
}

function visibleNewsOf(archive: VillageArchive, request: ArchiveReadRequest): ArchiveNews[] {
  if (request.observer.kind !== "RESIDENT") return [];
  const resident = request.observer.resident;
  return archive.news.filter(
    (news) => news.receipt.resident === resident && news.receipt.receivedAt <= request.at,
  );
}

function projectNews(news: ArchiveNews, index: number, context: ProjectionContext): ProjectedNews {
  const fact = archiveFactAt(context.archive.facts, news.occurrence);
  const claims =
    fact === undefined ? [] : projectClaims(news, fact, context.request, context.factAliases);
  return {
    alias: archiveAlias(index + 1),
    occurrence: projectAlias(news.occurrence, context.factAliases),
    perception: news.perception,
    receipt: news.receipt,
    allegedVersion: news.allegedVersion,
    lineage: {
      root: projectAlias(news.lineage.root, context.factAliases),
      parent: projectAlias(news.lineage.parent, context.newsAliases),
      depth: news.lineage.depth,
    },
    claims,
  };
}

function requestFailure(request: ArchiveReadRequest): ArchiveError | null {
  if (!isArchiveInt(request.at)) return archiveFailure("INVALID_READ", { field: "at" });
  if (!validArchiveReader(request.observer)) {
    return archiveFailure("INVALID_READ", { field: "observer" });
  }
  return null;
}

/**
 * Projects the archive for one observer at one cut. Fields and news copies
 * outside the observer's read rights or the cut are omitted; references are
 * replaced by contiguous local aliases, and omitted references become null.
 */
export function projectVillageArchive(
  archive: VillageArchive,
  request: ArchiveReadRequest,
): Result<ArchiveProjection, ArchiveError> {
  const invalid = requestFailure(request);
  if (invalid !== null) return err(invalid);
  const visibleNews = visibleNewsOf(archive, request);
  const visibleFacts = visibleFactsOf(archive, request, visibleNews);
  const factAliases = factAliasesOf(visibleFacts);
  const facts = visibleFacts.map((entry, index) =>
    projectFact(entry, archiveAlias(index + 1), factAliases),
  );
  const newsAliases = newsAliasesOf(visibleNews);
  const context: ProjectionContext = { archive, request, factAliases, newsAliases };
  const news = visibleNews.map((entry, index) => projectNews(entry, index, context));
  return ok({
    projectionVersion: ARCHIVE_PROJECTION_VERSION,
    observer: request.observer,
    cut: request.at,
    facts,
    news,
  });
}
