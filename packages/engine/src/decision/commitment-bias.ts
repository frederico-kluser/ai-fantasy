import { activeCommitment } from "../character/commitments.ts";
import type { ActLabel } from "../acts/label.ts";
import type { ActId } from "../presets/acts.ts";
import type { RequestObjectId } from "../presets/request-objects.ts";
import type { DecisionScene } from "./scene.ts";

const relevant: Readonly<Partial<Record<ActId, RequestObjectId>>> = {
  REQUEST: "PROMISE",
  OFFER: "HELP",
};

/** A private agreement can motivate a reminder or an offer to fulfill it. */
export function commitmentBias(scene: DecisionScene, label: ActLabel): number {
  const target = label.targets === "GROUP" ? undefined : label.targets[0];
  if (target === undefined || label.object === undefined || label.object !== relevant[label.act])
    return 0;
  const { id, commitments } = scene.author;
  const [from, to] = label.act === "REQUEST" ? [target, id] : [id, target];
  return activeCommitment(commitments, from, to, scene.slice ?? 0) === undefined ? 0 : 700;
}
