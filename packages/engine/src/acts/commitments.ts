/** Resolves the milestones of a promise using the exchange heard by both parties. */
import {
  activeCommitment,
  MAX_COMMITMENTS,
  withCommitment,
  type Commitment,
} from "../character/commitments.ts";
import type { CharacterState } from "../character/state.ts";
import type { CharacterId } from "../domain/ids.ts";
import type { ActFact } from "../memory/fact.ts";
import { applyDeltas, type StateDelta } from "./deltas.ts";
import type { Perceived } from "./perspectives.ts";

const VALID_FOR_SLICES = 2;
const FULFILLED_TRUST = 600;

export interface CommitmentContext {
  readonly source: ActFact;
  readonly reply: ActFact;
  readonly heard: readonly Perceived[];
  readonly slice: number;
}

interface CommitmentUpdate {
  readonly characters: readonly CharacterState[];
  readonly deltas: readonly StateDelta[];
}

function addresses(fact: ActFact, other: CharacterId): boolean {
  return fact.label.targets !== "GROUP" && fact.label.targets.includes(other);
}

function exchanged({ source, reply, heard }: CommitmentContext): boolean {
  return (
    addresses(source, reply.author) &&
    addresses(reply, source.author) &&
    heard.some(({ id, perspective }) => id === source.author && perspective === "DIRECT")
  );
}

function opened({ source, reply, slice }: CommitmentContext): Commitment {
  return {
    offer: source.id,
    accepted: reply.id,
    promisor: source.author,
    beneficiary: reply.author,
    object: "PROMISE",
    status: "ACTIVE",
    dueSlice: slice + VALID_FOR_SLICES,
    resolved: null,
  };
}

function heldBy(
  characters: readonly CharacterState[],
  from: CharacterId,
  to: CharacterId,
  slice: number,
) {
  const recipient = characters.find(({ id }) => id === to);
  return activeCommitment(recipient?.commitments, from, to, slice);
}

function withdrawing({ source, reply }: CommitmentContext): boolean {
  return (
    source.label.act === "REQUEST" &&
    source.label.object === "PROMISE" &&
    reply.label.act === "REFUSE"
  );
}

function acceptedOffer({ source, reply }: CommitmentContext): boolean {
  return (
    source.label.act === "OFFER" &&
    reply.label.act === "ACCEPT" &&
    (reply.band === "ACCEPT" || reply.band === "ENTHUSIASTIC")
  );
}

function available(characters: readonly CharacterState[], who: CharacterId): boolean {
  const holder = characters.find(({ id }) => id === who);
  if (holder === undefined) return false;
  const current = holder.commitments ?? [];
  return current.filter(({ status }) => status === "ACTIVE").length < MAX_COMMITMENTS;
}

function outcome(
  context: CommitmentContext,
  characters: readonly CharacterState[],
): Commitment | null {
  const { source, reply, slice } = context;
  if (withdrawing(context)) {
    const active = heldBy(characters, reply.author, source.author, slice);
    return active === undefined ? null : { ...active, status: "WITHDRAWN", resolved: reply.id };
  }
  if (!acceptedOffer(context)) return null;
  const active = heldBy(characters, source.author, reply.author, slice);
  if (
    source.label.object === "PROMISE" &&
    active === undefined &&
    available(characters, source.author) &&
    available(characters, reply.author)
  )
    return opened(context);
  if (source.label.object === "HELP" && active !== undefined) {
    return { ...active, status: "FULFILLED", resolved: reply.id };
  }
  return null;
}

/** Both parties update their own record; a witness gains no private commitment. */
export function trackCommitments(
  characters: readonly CharacterState[],
  context: CommitmentContext,
): CommitmentUpdate {
  const record = exchanged(context) ? outcome(context, characters) : null;
  if (record === null) return { characters, deltas: [] };
  const kept = characters.map((character) => {
    if (character.id !== record.promisor && character.id !== record.beneficiary) return character;
    return { ...character, commitments: withCommitment(character.commitments ?? [], record) };
  });
  const deltas: StateDelta[] =
    record.status === "FULFILLED"
      ? [
          {
            kind: "BOND",
            who: record.beneficiary,
            toward: record.promisor,
            axis: "trust",
            delta: FULFILLED_TRUST,
          },
        ]
      : [];
  return { characters: applyDeltas(kept, deltas), deltas };
}
