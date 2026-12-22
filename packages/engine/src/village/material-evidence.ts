/** Read only the focal resident's copy, at receipt time, before interpreting a material goal. */
import { TRANSACTION_INT_MAX } from "./transaction-types.ts";
import { BP_SCALE } from "../domain/math.ts";
import {
  projectVillageArchive,
  type ProjectedNews,
  type ProjectedSubject,
  type VillageArchive,
} from "./archive.ts";
import type { ResidentId } from "./ids.ts";
import type { Alias, OfferRow, Residence, Signal, Target } from "./material-schema.ts";

export interface Reader {
  readonly archive: VillageArchive;
  readonly resident: ResidentId;
  readonly currency: number;
}

function subjectKey(subject: ProjectedSubject | null) {
  if (subject?.kind === "PLACE") return "place" + String(subject.place);
  if (subject?.kind === "RESIDENT") return "resident" + String(subject.resident);
  if (subject?.kind === "EVENT") return "event" + String(subject.alias);
  return null;
}

function direct(copy: ProjectedNews) {
  return (
    copy.perception.observer === copy.receipt.resident &&
    copy.perception.perspective === "DIRECT" &&
    copy.lineage.depth === 0
  );
}

function fields(copy: ProjectedNews) {
  const claims = copy.claims;
  const mark = claims.find((row) => row.attribute === "FLAG");
  if (!mark || !mark.subject) return null;
  const key = subjectKey(mark.subject);
  if (
    !key ||
    claims.some(
      (row) => subjectKey(row.subject) !== key || row.value < 0 || row.value > TRANSACTION_INT_MAX,
    )
  )
    return null;
  if (mark.subject.kind === "EVENT" && mark.subject.alias !== copy.occurrence) return null;
  const { alias, receipt } = copy;
  const get = (id: "AMOUNT" | "COUNT" | "TERM" | "VALUE") =>
    claims.find((row) => row.attribute === id)?.value ?? -1;
  return {
    alias,
    at: receipt.receivedAt,
    flag: mark.value,
    subject: mark.subject,
    direct: direct(copy),
    amount: get("AMOUNT"),
    count: get("COUNT"),
    term: get("TERM"),
    value: get("VALUE"),
  };
}

type Evidence = NonNullable<ReturnType<typeof fields>>;

function read(reader: Reader, row: Alias) {
  const observer = { kind: "RESIDENT" as const, resident: reader.resident };
  const projected = projectVillageArchive(reader.archive, { observer, at: row.at });
  if (!projected.ok) return null;
  const news = projected.value.news[row.alias - 1];
  if (!news || news.alias !== row.alias || news.receipt.receivedAt !== row.at) return null;
  return fields(news);
}

function bp(value: number) {
  return value >= 0 && value <= BP_SCALE;
}

function residence(item: Evidence, base: number): Residence | null {
  const { alias, at, subject, amount, count, value, term } = item;
  const tenure = (["RENT", "SHARE", "BUY"] as const)[item.flag - base];
  if (!tenure || subject.kind !== "PLACE" || ![amount, count, value, term].every(bp)) return null;
  return {
    kind: "HOME",
    alias,
    at,
    home: subject.place,
    tenure,
    stability: amount,
    privacy: value,
    autonomy: term,
    prestige: count,
  };
}

function possession(item: Evidence): Signal | null {
  const { alias, at, term, value } = item;
  if (term < 0 || (value !== 0 && value !== 1)) return null;
  return { kind: "ITEM", alias, at, item: term, owned: value === 1 };
}
function personal(item: Evidence, currency: number): Signal | null {
  if (item.subject.kind !== "EVENT") return null;
  const { alias, at, amount, term, value, flag } = item;
  if (flag === 613)
    return {
      kind: "HOME",
      alias,
      at,
      home: null,
      tenure: "NONE",
      stability: 0,
      privacy: 0,
      autonomy: 0,
      prestige: 0,
    };
  if (flag === 643) return possession(item);
  if (flag === 644 && term > 0 && value > 0)
    return { kind: "WITHDRAW", alias, at, offer: term, reason: value };
  if (flag !== 645) return null;
  return validCredit(item, currency) ? { kind: "CREDIT", alias, at, amount, until: term } : null;
}

function validCredit(item: Evidence, currency: number) {
  return item.amount >= 0 && item.count === currency && item.term > item.at;
}

function reference(resident: number, item: Evidence): Signal | null {
  const { alias, at, subject, value } = item;
  if (subject.kind !== "RESIDENT" || subject.resident === resident || !bp(value)) return null;
  return { kind: "PEER", alias, at, resident: subject.resident, standard: value };
}

/** Reports can inform comparison. The focal resident must actually observe its own situation. */
export function readSignal(reader: Reader, row: Alias): Signal | null {
  const item = read(reader, row);
  if (!item) return null;
  if (item.flag === 642) return reference(reader.resident, item);
  if (!item.direct) return null;
  if (item.flag === 641 && item.subject.kind === "PLACE" && bp(item.value)) {
    return { ...row, kind: "FEAR", home: item.subject.place, fear: item.value };
  }
  return residence(item, 610) ?? personal(item, reader.currency);
}

function targetId(item: Evidence, kind: Target["kind"]) {
  if (kind === "ACQUIRE") return item.subject.kind === "EVENT" ? item.term : -1;
  return item.subject.kind === "PLACE" ? item.subject.place : -1;
}

function quote(reader: Reader, row: OfferRow) {
  const item = read(reader, row);
  if (!item || item.amount < 0 || item.value < 0 || item.count !== reader.currency) return null;
  const kind = (["RENT", "SHARE", "BUY", "LEAVE", "ACQUIRE"] as const)[item.flag - 630];
  if (!kind) return null;
  const target = targetId(item, kind);
  if (target < 0) return null;
  const cost = { money: item.amount, seconds: item.value, currency: item.count };
  return { kind, target, cost };
}

function compatible(kind: Target["kind"], target: number, features: Residence) {
  if (kind === "LEAVE") return features.home !== target;
  return features.home === target && features.tenure === kind;
}

/** An exit may specify another home. Other offers describe the exact place and tenure quoted. */
export function readTarget(reader: Reader, row: OfferRow): Target | null {
  const offer = quote(reader, row);
  if (!offer) return null;
  const { kind, target, cost } = offer;
  const { at, alias } = row;
  if (row.features === null) {
    if (kind !== "LEAVE" && kind !== "ACQUIRE") return null;
    return { at, alias, kind, target, cost, features: null };
  }
  const desired = read(reader, { at, alias: row.features });
  const features = desired ? residence(desired, 620) : null;
  if (!features || !compatible(kind, target, features)) return null;
  return { at, alias, kind, target, cost, features };
}
