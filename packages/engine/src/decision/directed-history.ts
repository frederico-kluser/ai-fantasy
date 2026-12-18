/** Local evidence about counterparts, derived from what the actor remembers. */
import type { ActLabel } from "../acts/label.ts";
import { directedDeficit } from "../character/drives.ts";
import type { Bp } from "../domain/bp.ts";
import type { CharacterId, FactId } from "../domain/ids.ts";
import { clampInt, div, mulBp } from "../domain/math.ts";
import { hasFactDetails } from "../memory/copy.ts";
import type { ActId } from "../presets/acts.ts";
import { offendersByCopy, type KnownFact } from "./facts.ts";
import { othersById, type DecisionScene } from "./scene.ts";

const LAST_DETAILED_EPISODES = 18;
const REPUTATION_LIMIT = 1500;
const EXPECTATION_LIMIT = 900;
const CONNECTION_ACTS: readonly ActId[] = ["APPROACH", "GREET", "TELL", "CHAT"];

export interface DirectedHistory {
  readonly target: CharacterId;
  readonly reputation: number;
  readonly cooperation: number;
  readonly intimacy: Bp;
  readonly evidence: readonly FactId[];
}

function knownEpisodes(scene: DecisionScene): KnownFact[] {
  const facts = new Map(scene.facts.map((fact) => [fact.id, fact]));
  return scene.author.memories
    .filter(hasFactDetails)
    .slice(-LAST_DETAILED_EPISODES)
    .flatMap((copy) => {
      const fact = facts.get(copy.fact);
      return fact === undefined ? [] : [{ fact, copy }];
    });
}

function priorConduct({ fact, copy }: KnownFact, partner: CharacterId): number {
  const direct = copy.perspective === "DIRECT";
  if (offendersByCopy(copy, fact).includes(partner))
    return -mulBp(copy.fidelity, direct ? 500 : 250);
  if (
    fact.kind === "ACT" &&
    fact.author === partner &&
    fact.label.act === "OFFER" &&
    fact.label.object === "HELP"
  ) {
    return mulBp(copy.fidelity, direct ? 400 : 200);
  }
  return 0;
}

function earlierResponse(
  { fact, copy }: KnownFact,
  observer: CharacterId,
  partner: CharacterId,
): number {
  if (fact.kind !== "ACT" || copy.perspective !== "DIRECT" || fact.author !== partner) return 0;
  const { targets, act } = fact.label;
  if (targets === "GROUP" || !targets.includes(observer) || fact.band === null) return 0;
  if (act === "REFUSE") return -300;
  if (act === "ACCEPT") return fact.band === "PARTIAL" ? 100 : 350;
  return 0;
}

function historyWith(
  scene: DecisionScene,
  episodes: readonly KnownFact[],
  target: CharacterId,
): DirectedHistory {
  const evidence = episodes.map((episode) => ({
    id: episode.fact.id,
    reputation: priorConduct(episode, target),
    cooperation: earlierResponse(episode, scene.author.id, target),
  }));
  return {
    target,
    reputation: clampInt(
      evidence.reduce((sum, entry) => sum + entry.reputation, 0),
      -REPUTATION_LIMIT,
      REPUTATION_LIMIT,
    ),
    cooperation: clampInt(
      evidence.reduce((sum, entry) => sum + entry.cooperation, 0),
      -EXPECTATION_LIMIT,
      EXPECTATION_LIMIT,
    ),
    intimacy: directedDeficit(scene.author.drives, "intimacy", target),
    evidence: evidence
      .filter(({ reputation, cooperation }) => reputation !== 0 || cooperation !== 0)
      .map(({ id }) => id),
  };
}

/** Derives each counterpart's history once without changing the actor's stable traits. */
export function directedHistory(scene: DecisionScene): DirectedHistory[] {
  const episodes = knownEpisodes(scene);
  return othersById(scene).map(({ id }) => historyWith(scene, episodes, id));
}

export function directedHistoryTerm(history: readonly DirectedHistory[], label: ActLabel): number {
  if (label.targets === "GROUP" || label.targets.length !== 1) return 0;
  const known = history.find(({ target }) => target === label.targets[0]);
  if (known === undefined) return 0;
  if (label.act === "REQUEST") return known.cooperation;
  const connection = Math.min(600, div(known.intimacy, 3));
  if (label.act === "TELL" && label.topic.type === "SECRET")
    return connection + div(known.reputation, 2);
  return CONNECTION_ACTS.includes(label.act) ? connection : 0;
}
