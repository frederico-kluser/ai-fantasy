/** What an author can recall about delivering the same episode to a listener. */
import type { ActLabel } from "../acts/label.ts";
import type { CharacterId, FactId } from "../domain/ids.ts";
import { div } from "../domain/math.ts";
import { hasFactDetails } from "../memory/copy.ts";
import type { ActFact } from "../memory/fact.ts";
import { groupListeners, type DecisionScene } from "./scene.ts";

const ECHO_COST = 900;
const REPORT_WINDOW = 48;
const MAX_REFERENCES = 8;

export interface TopicProgress {
  readonly root: FactId | null;
  readonly audience: number;
  readonly informed: number;
  readonly adjustment: number;
}

const UNOBSERVED: TopicProgress = { root: null, audience: 0, informed: 0, adjustment: 0 };

function reportReference(label: ActLabel): FactId | null {
  return label.act === "TELL" && "fact" in label.topic ? label.topic.fact : null;
}

/** Resolves a report chain within the author's own remembered details. */
function rootOf(
  scene: DecisionScene,
  initial: FactId,
  accessible: ReadonlySet<FactId>,
): FactId | null {
  if (!accessible.has(initial)) return null;
  let root = initial;
  for (let i = 0; i < MAX_REFERENCES; i += 1) {
    const episode = scene.facts.find(({ id }) => id === root);
    const parent = episode?.kind === "ACT" ? reportReference(episode.label) : null;
    if (parent === null || parent >= root || !accessible.has(parent)) break;
    root = parent;
  }
  return root;
}

function listeners(scene: DecisionScene, label: ActLabel): readonly CharacterId[] {
  return label.targets === "GROUP" ? groupListeners(scene).map(({ id }) => id) : label.targets;
}

function freshDelivery(scene: DecisionScene, candidate: ActLabel, fact: ActFact): boolean {
  const withinWindow = scene.tick === undefined || scene.tick - fact.tick <= REPORT_WINDOW;
  return (
    fact.id >= scene.sliceStart &&
    fact.author === scene.author.id &&
    fact.label.isFalse === candidate.isFalse &&
    fact.label.blamed === candidate.blamed &&
    withinWindow
  );
}

function confirmedAudience(
  scene: DecisionScene,
  candidate: ActLabel,
  root: FactId,
  accessible: ReadonlySet<FactId>,
): ReadonlySet<CharacterId> {
  return new Set(
    scene.facts.flatMap((fact) => {
      if (fact.kind !== "ACT" || !freshDelivery(scene, candidate, fact)) return [];
      const { targets } = fact.label;
      const reference = reportReference(fact.label);
      if (
        reference === null ||
        targets === "GROUP" ||
        rootOf(scene, reference, accessible) !== root
      )
        return [];
      return targets;
    }),
  );
}

/** Penalizes only deliveries the author can establish from its own targeted acts. */
export function topicProgress(scene: DecisionScene, label: ActLabel): TopicProgress {
  const reference = reportReference(label);
  if (reference === null) return UNOBSERVED;
  const accessible = new Set(scene.author.memories.filter(hasFactDetails).map(({ fact }) => fact));
  const root = rootOf(scene, reference, accessible);
  if (root === null) return UNOBSERVED;
  const audience = listeners(scene, label);
  const confirmed = confirmedAudience(scene, label, root, accessible);
  const informed = audience.filter((id) => confirmed.has(id)).length;
  return {
    root,
    audience: audience.length,
    informed,
    adjustment: audience.length === 0 ? 0 : div(0 - ECHO_COST * informed, audience.length),
  };
}
