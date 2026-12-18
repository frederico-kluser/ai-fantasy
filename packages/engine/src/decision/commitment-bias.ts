import { activeCommitment } from "../character/commitments.ts";
import type { ActLabel } from "../acts/label.ts";
import type { DecisionScene } from "./scene.ts";

/** A private agreement can motivate a reminder or an offer to fulfill it. */
export function commitmentBias(scene: DecisionScene, label: ActLabel): number {
  const reminder = label.act === "REQUEST" && label.object === "PROMISE";
  const delivery = label.act === "OFFER" && label.object === "HELP";
  const target = label.targets === "GROUP" ? undefined : label.targets[0];
  if (target === undefined || (!reminder && !delivery)) return 0;
  const { id, commitments } = scene.author;
  const from = reminder ? target : id;
  const to = reminder ? id : target;
  return activeCommitment(commitments, from, to, scene.slice ?? 0) === undefined ? 0 : 700;
}
