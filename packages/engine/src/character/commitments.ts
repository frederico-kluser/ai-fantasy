/** A durable agreement, held only by the two people who heard it accepted. */
import type { CharacterId, FactId } from "../domain/ids.ts";

export const MAX_COMMITMENTS = 12;

export type CommitmentStatus = "ACTIVE" | "FULFILLED" | "WITHDRAWN" | "EXPIRED";

export interface Commitment {
  readonly offer: FactId;
  readonly accepted: FactId;
  readonly promisor: CharacterId;
  readonly beneficiary: CharacterId;
  readonly object: "PROMISE";
  readonly dueSlice: number;
  readonly status: CommitmentStatus;
  readonly resolved: FactId | null;
}

/** The promise which this person can refer to in a later exchange. */
export function activeCommitment(
  records: readonly Commitment[] | undefined,
  promisor: CharacterId,
  beneficiary: CharacterId,
  slice: number,
): Commitment | undefined {
  return records?.find(
    (record) =>
      record.promisor === promisor &&
      record.beneficiary === beneficiary &&
      record.status === "ACTIVE" &&
      record.dueSlice >= slice,
  );
}

function atSlice(record: Commitment, slice: number): Commitment {
  return record.status === "ACTIVE" && record.dueSlice < slice
    ? { ...record, status: "EXPIRED" }
    : record;
}

/** Keeps active agreements first, then the newest closed agreements, in canonical id order. */
export function withCommitment(held: readonly Commitment[], record: Commitment): Commitment[] {
  return [...held.filter(({ accepted }) => accepted !== record.accepted), record]
    .sort(
      (a, b) =>
        Number(b.status === "ACTIVE") - Number(a.status === "ACTIVE") || b.accepted - a.accepted,
    )
    .slice(0, MAX_COMMITMENTS)
    .sort((a, b) => a.accepted - b.accepted);
}

export function expireCommitments(held: readonly Commitment[], slice: number): Commitment[] {
  return held.map((record) => atSlice(record, slice));
}
