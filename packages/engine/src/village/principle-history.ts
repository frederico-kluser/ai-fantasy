/** Reconstruct durable consequences from the actor's own receipts, at their original cuts. */
import { BP_SCALE, div, mulBp } from "../domain/math.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { canonicalize } from "../session/canonical.ts";
import { projectVillageArchive, type ProjectedNews } from "./archive.ts";
import type { Instant } from "./calendar.ts";
import { prepareEpisodeRevision, type EpisodeRevision } from "./episodes.ts";
import {
  principleSchema,
  type Breach,
  type Threat,
  type Word,
  type VillageConscience,
  type VillageConscienceContext,
  type VillagePrincipleError,
  type VillageConductProposal,
} from "./principle-schema.ts";

const WARNING = 7050;
const BREACH = 7051;
const OFFER = 7052;
const REJECT = 7053;
const ACCEPT = 7054;

interface Notice {
  at: Instant;
  actedAt: Instant;
  actorAlias: ProjectedNews["alias"];
  flag: number;
  cause: number;
  code: number;
  amount: number;
}
interface RecordBook {
  word: Word;
  at: Instant;
  revision: EpisodeRevision;
  proposals: readonly VillageConductProposal[];
  events: Map<number, Breach>;
  conviction: number;
  warnings: Map<number, Threat>;
}

function own(copy: ProjectedNews, { resident }: Word) {
  if (
    copy.perception.observer !== resident ||
    copy.perception.perspective !== "DIRECT" ||
    copy.lineage.depth !== 0
  )
    return false;
  return (
    copy.claims.length === 5 &&
    copy.claims.every(
      (row) =>
        row.subject?.kind === "RESIDENT" &&
        row.subject.resident === resident &&
        row.origin === "DIRECT_HISTORY",
    )
  );
}
function notice(copy: ProjectedNews, word: Word): Notice | null {
  if (!own(copy, word)) return null;
  const fields = new Map(copy.claims.map((item) => [item.attribute, item.value]));
  const get = (field: "FLAG" | "COUNT" | "VALUE" | "AMOUNT") => fields.get(field) ?? -1;
  const flag = get("FLAG");
  if (flag < WARNING || flag > ACCEPT || fields.get("TERM") !== word.id) return null;
  const cause = get("COUNT");
  const code = get("VALUE");
  const amount = get("AMOUNT");
  const at = copy.receipt.receivedAt;
  const actedAt = copy.perception.perceivedAt;
  if (actedAt < word.since || Math.min(cause, code, amount) < 0) return null;
  return { flag, cause, code, amount, at, actedAt, actorAlias: copy.alias };
}
function order(a: Notice, b: Notice) {
  return (
    a.at - b.at ||
    a.actedAt - b.actedAt ||
    a.flag - b.flag ||
    a.cause - b.cause ||
    a.actorAlias - b.actorAlias
  );
}
function observations({ revision, word, at }: RecordBook) {
  const observer = { kind: "RESIDENT" as const, resident: word.resident };
  const result = projectVillageArchive(revision.archive, { observer, at });
  if (!result.ok) return null;
  const known: Notice[] = [];
  for (const copy of result.value.news) {
    const event = notice(copy, word);
    if (event) known.push(event);
  }
  return known.sort(order);
}

function warning(book: RecordBook, item: Notice) {
  if (item.cause !== book.word.friend) return true;
  if (!item.amount || item.amount > BP_SCALE || item.code === book.word.resident) return false;
  const previous = book.warnings.get(item.at);
  if (previous) return previous.dependent === item.code && previous.loss === item.amount;
  book.warnings.set(item.at, { dependent: item.code, loss: item.amount, at: item.at });
  return true;
}

function supports(choice: VillageConductProposal, word: Word, item: Notice) {
  const { conscience, panel, receipt } = choice;
  return (
    conscience.id === word.id &&
    conscience.friend === word.friend &&
    conscience.resident === word.resident &&
    conscience.since === word.since &&
    conscience.opening === word.conviction &&
    receipt.address.cause === item.cause &&
    panel.at <= item.actedAt
  );
}

function causeOf({
  cause,
  task,
  actedAt,
  at,
  guilt,
  before,
  after,
}: VillageConscience["breaches"][number]) {
  return { cause, task, actedAt, at, guilt, before, after };
}
function sameEvidence(book: RecordBook, { conscience, panel }: VillageConductProposal) {
  const prior = [...book.events.values()].filter((row) => row.at <= panel.at).map(causeOf);
  if (canonicalize(prior) !== canonicalize(conscience.breaches.map(causeOf))) return false;
  const warning = book.warnings.get(panel.at);
  return (
    warning?.dependent === conscience.threat?.dependent && warning?.loss === conscience.threat?.loss
  );
}
function authorized(book: RecordBook, item: Notice) {
  const matching = book.proposals.filter((choice) => supports(choice, book.word, item));
  const proposal = matching[0];
  if (!proposal?.violates || proposal.panel.until <= item.actedAt) return false;
  if (matching.slice(1).some((choice) => canonicalize(choice) !== canonicalize(proposal)))
    return false;
  if (!sameEvidence(book, proposal)) return false;
  const { selected, receipt, conflict } = proposal;
  return (
    selected.source === "TASK" && selected.id === item.code && receipt.outcome === conflict.group
  );
}

function transgression(book: RecordBook, item: Notice) {
  const previous = book.events.get(item.cause);
  if (previous) return previous.task === item.code && previous.actedAt === item.actedAt;
  if (!authorized(book, item)) return false;
  const memory = book.revision.original(book.word.resident, book.at, item.actorAlias);
  if (!memory || memory.receivedAt !== item.at || memory.details.length !== 5) return false;
  const guilt = mulBp(memory.importance, memory.fidelity);
  const before = book.conviction;
  const after = Math.min(BP_SCALE, before + div(guilt, 1000));
  book.events.set(item.cause, {
    cause: item.cause,
    task: item.code,
    at: item.at,
    actedAt: item.actedAt,
    alias: memory.alias,
    guilt,
    before,
    after,
    repair: null,
  });
  book.conviction = after;
  return true;
}

function offer(entry: Breach, item: Notice) {
  const { repair } = entry;
  if (repair) return repair.attempt === item.code;
  if (!entry.guilt) return false;
  entry.repair = { attempt: item.code, at: item.at, answer: null, answeredAt: null };
  return true;
}
function reconcile(book: RecordBook, item: Notice) {
  const entry = book.events.get(item.cause);
  if (!entry || !item.code || item.actedAt < entry.at) return false;
  if (item.flag === OFFER) return offer(entry, item);
  const { repair } = entry;
  if (!repair || repair.attempt !== item.code || item.actedAt < repair.at) return false;
  const answer = item.flag === REJECT ? "REJECTED" : "ACCEPTED";
  if (repair.answer !== null) return repair.answer === answer;
  repair.answer = answer;
  repair.answeredAt = item.at;
  return true;
}

function apply(book: RecordBook, item: Notice) {
  if (item.flag === WARNING) return warning(book, item);
  if (item.amount !== book.word.friend) return false;
  if (item.flag === BREACH) return transgression(book, item);
  return reconcile(book, item);
}

function snapshot({ word, at, events, conviction, warnings }: RecordBook): VillageConscience {
  const threat = warnings.get(at) ?? null;
  const breaches = [...events.values()].sort(
    (a, b) => a.at - b.at || a.actedAt - b.actedAt || a.cause - b.cause,
  );
  const appraisals = breaches
    .filter((row) => row.at === at && row.guilt > 0)
    .map((row) => ({ alias: row.alias, signal: "REMORSE" as const }))
    .sort((a, b) => a.alias - b.alias);
  const appraisal = appraisals.length
    ? { formatVersion: 1 as const, resident: word.resident, at, appraisals }
    : null;
  return { ...word, at, opening: word.conviction, conviction, breaches, threat, appraisal };
}

/** Rebuild the actor's conviction, remorse and repair attempts. Reading a proposal alone has no effect.
 * The appraisal, when present, belongs in the one PSI-03 batch at this exact receipt time.
 */
export function villageConscienceAt(
  context: VillageConscienceContext,
  raw: unknown,
  at: Instant,
): Result<VillageConscience, VillagePrincipleError> {
  const parsed = principleSchema.safeParse(raw);
  if (!parsed.success || !Number.isSafeInteger(at) || at < parsed.data.since)
    return err({ code: "INVALID_PRINCIPLE" });
  const revision = prepareEpisodeRevision(context.archive, context.impressions);
  if (!revision.ok) return err({ code: "INVALID_HISTORY" });
  const word = parsed.data;
  const book: RecordBook = {
    word,
    at,
    revision: revision.value,
    proposals: context.proposals ?? [],
    events: new Map(),
    conviction: word.conviction,
    warnings: new Map(),
  };
  const seen = observations(book);
  if (!seen || !seen.every((item) => apply(book, item))) return err({ code: "INVALID_HISTORY" });
  return ok(snapshot(book));
}
