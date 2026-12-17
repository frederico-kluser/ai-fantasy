/** Reviewing a live reading against the intended act of the golden scene. */
import { canonicalize, step, type ActLabel, type Session } from "@ai-fantasy/engine";

function intentionOf(label: ActLabel): string {
  return canonicalize({ ...label, intensity: 0 });
}

/** Accepts the model's intensity when its intent matches the script and the engine accepts it. */
export function reviewedAct(
  session: Session,
  intended: ActLabel,
  candidate: ActLabel | null,
): ActLabel {
  if (candidate === null || intentionOf(candidate) !== intentionOf(intended)) {
    return intended;
  }
  return step(session.state, { kind: "PLAYER_ACT", act: candidate }).ok ? candidate : intended;
}
