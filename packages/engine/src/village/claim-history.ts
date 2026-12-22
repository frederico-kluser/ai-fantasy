/** Compile a validated village revision into recipient-specific timelines (PSI-02). */
import { itemAt } from "../domain/lookup.ts";
import { compareArchiveNumbers } from "./archive-shared.ts";
import type { ArchiveNews, ArchiveNewsId } from "./archive-types.ts";
import type { Instant } from "./calendar.ts";
import type { VillageClaimDiagnostic, VillageClaimRecord } from "./claims.ts";
import { NAME_THRESHOLD, type EpisodeRevision } from "./episodes.ts";
import type { ResidentId } from "./ids.ts";

/** A local index entry. Only the coordinator retains receipt numbers and invalidations. */
export interface PrivateAssertion {
  readonly receipt: ArchiveNewsId;
  readonly owner: ResidentId;
  readonly topic: number;
  readonly at: Instant;
  readonly version: number;
  readonly observed: boolean;
  readonly origin: ResidentId | null;
  readonly trust: number;
  withdrawnAt?: Instant;
}

interface Delivery extends PrivateAssertion {
  readonly action: VillageClaimRecord["action"];
  readonly target: number | null;
}

interface Timeline {
  readonly byId: Map<number, Delivery>;
  readonly blocks: Map<string, Delivery[]>;
  readonly latest: Map<string, Delivery>;
  readonly topics: Map<string, PrivateAssertion[]>;
}

/** An address internal to the coordinator, never a public archive id. */
export function claimAddress(resident: number, proposition: number): string {
  return String(resident) + ":" + String(proposition);
}

/** Evidence requires at least one accessible detail of the message at this cut. */
function retained(revision: EpisodeRevision, claim: PrivateAssertion, at: Instant) {
  const copy = revision.recall(claim.receipt, at);
  if (copy === null || copy.version === null || copy.details.length === 0) return null;
  return {
    ...copy,
    origin: claim.observed || copy.fidelity >= NAME_THRESHOLD ? claim.origin : null,
  };
}

function validRecord(
  revision: EpisodeRevision,
  news: ArchiveNews,
  record: VillageClaimRecord,
): boolean {
  if (record.resident !== news.receipt.resident) return false;
  const correction = record.action === "RETRACT" || record.action === "CORRECT";
  if (correction !== (record.target !== null)) return false;
  if (record.action !== "OBSERVE") return record.cue !== "SELF";
  const fact = itemAt(revision.archive.facts, news.occurrence);
  return (
    record.cue === "SELF" &&
    news.lineage.parent === null &&
    news.perception.perspective === "DIRECT" &&
    fact.kind !== "SPEECH"
  );
}

function citedOrigin(
  revision: EpisodeRevision,
  teller: Delivery | undefined,
  at: Instant,
): ResidentId | null {
  // A witness's identity requires a named first-person report.
  if (teller === undefined || teller.observed) return null;
  return retained(revision, teller, at)?.origin ?? null;
}

function perceivedOrigin(
  revision: EpisodeRevision,
  previous: ReadonlyMap<number, Delivery>,
  record: VillageClaimRecord,
  news: ArchiveNews,
): ResidentId | null {
  const { resident, receivedAt } = news.receipt;
  if (record.cue === "SELF") return resident;
  const copy = revision.recall(news.id, receivedAt);
  if (copy === null || copy.fidelity < NAME_THRESHOLD) return null;
  if (record.cue === "SPEAKER") return copy.reportedBy;
  if (record.cue !== "CITED" || news.lineage.parent === null) return null;
  return citedOrigin(revision, previous.get(news.lineage.parent), receivedAt);
}

function delivery(
  revision: EpisodeRevision,
  previous: ReadonlyMap<number, Delivery>,
  record: VillageClaimRecord,
  news: ArchiveNews,
): Delivery {
  return {
    receipt: news.id,
    owner: news.receipt.resident,
    topic: record.proposition,
    at: news.receipt.receivedAt,
    version: news.allegedVersion.version,
    observed: record.action === "OBSERVE",
    origin: perceivedOrigin(revision, previous, record, news),
    trust: record.trust,
    action: record.action,
    target: record.target,
  };
}

function blockKey(claim: Delivery, origin: ResidentId | null): string {
  return [claimAddress(claim.owner, claim.topic), claim.version, origin ?? "unknown"].join(":");
}

function withdraw(state: Timeline, target: Delivery, at: Instant, origin: ResidentId | null): void {
  const key = blockKey(target, origin);
  for (const claim of state.blocks.get(key) ?? []) claim.withdrawnAt = at;
  state.blocks.delete(key);
}

function withdrawAccount(state: Timeline, target: Delivery, at: Instant): void {
  withdraw(state, target, at, target.origin);
  // Unnamed echoes were never independent corroboration of the account.
  if (target.origin !== null) withdraw(state, target, at, null);
}

function correct(
  revision: EpisodeRevision,
  state: Timeline,
  claim: Delivery,
  target: Delivery | undefined,
): "LINKED" | "UNLINKED" | "INVALID" {
  if (
    target === undefined ||
    target.owner !== claim.owner ||
    target.topic !== claim.topic ||
    target.observed
  )
    return "INVALID";
  if (target.withdrawnAt !== undefined || retained(revision, claim, claim.at) === null)
    return "UNLINKED";
  const remembered = retained(revision, target, claim.at);
  if (remembered?.origin !== claim.origin || target.origin !== claim.origin) return "UNLINKED";
  withdrawAccount(state, target, claim.at);
  return "LINKED";
}

function append<T>(map: Map<string, T[]>, key: string, value: T): void {
  const group = map.get(key);
  if (group === undefined) map.set(key, [value]);
  else group.push(value);
}

function trackReport(revision: EpisodeRevision, state: Timeline, claim: Delivery): void {
  if (claim.origin !== null) {
    const key = [claimAddress(claim.owner, claim.topic), claim.origin].join(":");
    const previous = state.latest.get(key);
    if (
      previous !== undefined &&
      previous.withdrawnAt === undefined &&
      previous.version !== claim.version &&
      retained(revision, previous, claim.at)?.origin === claim.origin
    ) {
      withdrawAccount(state, previous, claim.at);
    }
    state.latest.set(key, claim);
  }
  append(state.blocks, blockKey(claim, claim.origin), claim);
}

function applyDelivery(revision: EpisodeRevision, state: Timeline, claim: Delivery): boolean {
  if (claim.target !== null) {
    const result = correct(revision, state, claim, state.byId.get(claim.target));
    if (result === "INVALID") return false;
    if (result === "UNLINKED" || claim.action === "RETRACT") return true;
  }
  state.byId.set(claim.receipt, claim);
  if (!claim.observed) trackReport(revision, state, claim);
  append(state.topics, claimAddress(claim.owner, claim.topic), claim);
  return true;
}

function receiptOrder(a: Delivery, b: Delivery): number {
  return compareArchiveNumbers(a.at, b.at) || compareArchiveNumbers(a.receipt, b.receipt);
}

function timelines(revision: EpisodeRevision, deliveries: readonly Delivery[]) {
  const state: Timeline = {
    byId: new Map(),
    blocks: new Map(),
    latest: new Map(),
    topics: new Map(),
  };
  for (const claim of deliveries.toSorted(receiptOrder)) {
    if (!applyDelivery(revision, state, claim)) return null;
  }
  return state.topics;
}

/** Split true provenance from the evidence that a resident can use. */
export function claimHistory(revision: EpisodeRevision, rows: readonly VillageClaimRecord[]) {
  const records = new Map(rows.map((entry) => [entry.news, entry]));
  if (records.size !== rows.length) return null;
  const earlier = new Map<number, Delivery>();
  const deliveries: Delivery[] = [];
  const roots: ArchiveNewsId[] = [];
  const diagnostics: VillageClaimDiagnostic[] = [];
  for (const news of revision.archive.news) {
    const parent = news.lineage.parent;
    const root = parent === null ? news.id : itemAt(roots, parent);
    roots.push(root);
    const record = records.get(news.id);
    if (record === undefined) continue;
    if (!validRecord(revision, news, record)) return null;
    const item = delivery(revision, earlier, record, news);
    earlier.set(news.id, item);
    deliveries.push(item);
    const { author } = itemAt(revision.archive.facts, news.occurrence);
    diagnostics.push({
      news: news.id,
      root,
      occurrence: news.occurrence,
      source: news.perception.observer,
      author,
      diagnosis: record.diagnosis,
    });
  }
  if (deliveries.length !== rows.length) return null;
  const topics = timelines(revision, deliveries);
  return topics === null ? null : { diagnostics, topics };
}

/** Personal clues only. This is the entire input available to the voting rules. */
export interface ClaimSignal {
  readonly version: number;
  readonly origin: ResidentId | null;
  readonly reportedBy: ResidentId | null;
  readonly observed: boolean;
  readonly receivedAt: Instant;
  readonly fidelity: number;
  readonly trust: number;
}

/** Keep the cut, loss of detail and withdrawal independent of query order. */
export function signalsAt(
  revision: EpisodeRevision,
  history: readonly PrivateAssertion[],
  at: Instant,
): ClaimSignal[] {
  const inputs: ClaimSignal[] = [];
  for (const claim of history) {
    if (claim.at > at) break;
    if (claim.withdrawnAt !== undefined && claim.withdrawnAt <= at) continue;
    const copy = retained(revision, claim, at);
    if (copy === null) continue;
    inputs.push({
      version: claim.version,
      origin: copy.origin,
      reportedBy: copy.reportedBy,
      observed: claim.observed,
      receivedAt: copy.receivedAt,
      fidelity: copy.fidelity,
      trust: copy.reportedBy === null ? 0 : claim.trust,
    });
  }
  return inputs;
}
