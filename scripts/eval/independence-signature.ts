/** The single trajectory signature compared for outbound and return (BASE-05). */
import { isDeepStrictEqual } from "node:util";

import {
  canonicalize,
  OBLIGATION_TTL_TICKS,
  type SceneState,
  type Session,
} from "@ai-fantasy/engine";

import type { TrajectoryDifference, TrajectorySignature } from "./independence-model.ts";

type ScheduledCharacter = Pick<SceneState["characters"][number], "id" | "commitments">;

function commitmentSchedule(character: ScheduledCharacter) {
  return {
    id: character.id,
    commitments: (character.commitments ?? [])
      .filter(({ status }) => status === "ACTIVE")
      .map(({ offer, accepted, promisor, beneficiary, object, dueSlice, status }) => ({
        offer,
        accepted,
        promisor,
        beneficiary,
        object,
        dueSlice,
        status,
      })),
  };
}

function castSchedule(state: SceneState) {
  const cast: readonly ScheduledCharacter[] = [...state.characters, ...state.offstage];
  return [...cast].sort((left, right) => left.id - right.id).map(commitmentSchedule);
}

/**
 * The logical agenda of the conversation state: the slice and tick, the
 * deadlines of pending obligations and the due slice of active commitments.
 * A future village must map its own typed schedule to this canonical field.
 */
export function logicalAgenda(state: SceneState): string {
  return canonicalize({
    slice: state.world.slice,
    tick: state.tick,
    obligations: state.obligations.map(({ fact, debtor, creditor, act, tick }) => ({
      fact,
      debtor,
      creditor,
      act,
      dueTick: tick + OBLIGATION_TTL_TICKS,
    })),
    commitments: castSchedule(state),
  });
}

/** The canonical next-draw state: RNG streams, sequence, forced draws and mode. */
export function nextDrawOf(state: SceneState): string {
  return canonicalize({ rng: state.rng, forced: state.forced, drawMode: state.drawMode });
}

/** The shared signature of an outbound trajectory and its return. */
export function signatureOfSession(
  session: Session,
  hashes: readonly string[],
): TrajectorySignature {
  return {
    hashes: [...hashes],
    agenda: logicalAgenda(session.state),
    nextDraw: nextDrawOf(session.state),
  };
}

/** Reports where two trajectory signatures differ, in the order hashes → agenda → next draw. */
export function compareTrajectories(
  left: TrajectorySignature,
  right: TrajectorySignature,
): TrajectoryDifference[] {
  const differences: TrajectoryDifference[] = [];
  if (!isDeepStrictEqual(left.hashes, right.hashes)) {
    differences.push({ field: "hashes", message: "the state hashes differ" });
  }
  if (left.agenda !== right.agenda) {
    differences.push({ field: "agenda", message: "the logical agenda differs" });
  }
  if (left.nextDraw !== right.nextDraw) {
    differences.push({ field: "nextDraw", message: "the next draw differs" });
  }
  return differences;
}
