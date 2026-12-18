/**
 * The act of a decision point (simulation-model §16 step 5), composed from the
 * exported steps of the acts rules on the drawer of the tick, in the order
 * `resolveAct` documents: validate and mark the interruption (5.1); who
 * perceives the act and how each `DIRECT` listener reads its tone (5.2); the
 * consequences, then the obligations (5.3); the fact, the copies and the
 * deferred history (5.4); the tendencies of the author (5.5);
 * the destination of a movement (5.6).
 */
import { appraiseAct, type Appraisal } from "../acts/appraisal.ts";
import { actInterests } from "../acts/appraisal-context.ts";
import { trackCommitments } from "../acts/commitments.ts";
import type { StateDelta } from "../acts/deltas.ts";
import { applyDeferredHistory } from "../acts/history-effects.ts";
import type { ActLabel, OutcomeBand } from "../acts/label.ts";
import { movementOf, type MovementOutcome } from "../acts/movement.ts";
import {
  answeredObligation,
  createObligations,
  isInterruption,
  settleObligations,
  type Obligation,
} from "../acts/obligations.ts";
import { perceiveAct, type Perceived } from "../acts/perspectives.ts";
import type { ListenerView } from "../acts/resolve.ts";
import { actEntry, actTicks } from "../acts/rules.ts";
import { readerView, readTone } from "../acts/tone.ts";
import { validateAct, type ActError } from "../acts/validate.ts";
import type { CharacterState } from "../character/state.ts";
import type { TickContext } from "../context/scene.ts";
import { compareIds, type CharacterId } from "../domain/ids.ts";
import { err, ok, type Result } from "../domain/result.ts";
import { recordAct, type Recorded } from "../memory/record.ts";
import type { Drawer } from "../rng/drawer.ts";
import { cellDistance } from "../space/grid.ts";
import { afterAct, noteReachedGoals, startLeaving, type TurnState } from "../turns/state.ts";
import { knownFactsOf, statusChanges, type ActListener, type EngineEvent } from "./events.ts";
import { attentionFor } from "../acts/attention.ts";
import { privateApproach } from "./private-approach.ts";
import { withObligations, type SceneState, type Walker } from "./state.ts";
import { updateTendencies } from "./tendencies.ts";
import type { TickPlan } from "./ticks.ts";
import { characterOf, gridOf, nowAt, presentIds, rulesOf } from "./view.ts";

/** The act to resolve at the decision point of `state.tick`. */
export interface SceneAct {
  readonly author: CharacterId;
  readonly label: ActLabel;
  /** The band drawn for the request an author in `AUTO` answers (dialogue-acts §8.2). */
  readonly band?: OutcomeBand | undefined;
}

/** A resolved act: the state before the ticks advance, its events and how the ticks go. */
export interface ResolvedAct {
  readonly state: SceneState;
  readonly events: readonly EngineEvent[];
  readonly plan: TickPlan;
}

/** Who perceived the act and how each `DIRECT` listener read it (sub-step 5.2). */
interface Hearing {
  readonly perceived: readonly Perceived[];
  readonly listeners: readonly ListenerView[];
}

/** What sub-steps 5.2 to 5.5 made of the act. */
interface Outcome {
  readonly hearing: Hearing;
  readonly appraisal: Appraisal;
  /** The fact, the record and the characters after the copies, the history and the tendencies. */
  readonly recorded: Recorded & { readonly commitmentDeltas: readonly StateDelta[] };
  readonly obligations: readonly Obligation[];
}

function othersOf(state: SceneState, author: CharacterId): CharacterState[] {
  return state.characters.filter((character) => character.id !== author);
}

function readListener(
  drawer: Drawer,
  state: SceneState,
  act: SceneAct,
  heard: { readonly seen: Perceived; readonly noise: TickContext["noise"] },
): ListenerView {
  const { id, perspective } = heard.seen;
  if (perspective !== "DIRECT") {
    return { id, perspective, reading: null };
  }
  const author = characterOf(state, act.author);
  const listener = characterOf(state, id);
  const reading = readTone(drawer, rulesOf(state), {
    tone: act.label.tone,
    listener: id,
    reader: readerView(listener, author.id),
    distance: cellDistance(gridOf(state), author.cell, listener.cell),
    noise: heard.noise,
  });
  return { id, perspective, reading };
}

function hear(drawer: Drawer, state: SceneState, act: SceneAct, now: TickContext): Hearing {
  const attention = { ...state, sliceStart: state.world.sliceStart };
  const perceived = perceiveAct(drawer, {
    grid: gridOf(state),
    now: { noise: now.noise, vision: now.vision },
    author: characterOf(state, act.author),
    label: act.label,
    speech: actEntry(rulesOf(state), act.label.act).speech,
    others: othersOf(state, act.author),
    attention: (who) => attentionFor(attention, act.author, act.label, characterOf(state, who)),
  });
  const listeners = perceived.map((seen) =>
    readListener(drawer, state, act, { seen, noise: now.noise }),
  );
  return { perceived, listeners };
}

function noteCommitment(state: SceneState, recorded: Recorded, heard: readonly Perceived[]) {
  const reply = recorded.fact;
  const owed = answeredObligation(state.obligations, reply.author, reply.label);
  if (owed === undefined) return { characters: recorded.characters, deltas: [] };
  const source = state.facts.find(({ id }) => id === owed.fact);
  if (source?.kind !== "ACT") return { characters: recorded.characters, deltas: [] };
  return trackCommitments(recorded.characters, { source, reply, heard, slice: state.world.slice });
}

/** The fact and the copies (5.4), the deferred history and the tendencies (5.5). */
function record(state: SceneState, act: SceneAct, hearing: Hearing, appraisal: Appraisal) {
  const recorded = recordAct({
    facts: state.facts,
    sliceStart: state.world.sliceStart,
    tick: state.tick,
    author: act.author,
    label: act.label,
    perceived: hearing.perceived,
    characters: appraisal.characters,
    appraisal: appraisal.record,
  });
  const tracked = noteCommitment(state, recorded, hearing.perceived);
  const informed = applyDeferredHistory(
    appraisal.characters,
    tracked.characters,
    recorded.facts,
    state.world.presets.historyEvents,
  );
  const characters = updateTendencies({
    state,
    characters: informed,
    author: act.author,
    label: act.label,
    appraisal,
  });
  return { ...recorded, characters, commitmentDeltas: tracked.deltas };
}

/** Sub-steps 5.2 to 5.5: hearing, consequences, obligations, record and tendencies. */
function outcomeOf(drawer: Drawer, state: SceneState, act: SceneAct, now: TickContext): Outcome {
  const hearing = hear(drawer, state, act, now);
  const appraisal = appraiseAct(drawer, {
    objects: state.world.presets.requestObjects,
    author: act.author,
    label: act.label,
    listeners: hearing.listeners,
    characters: state.characters,
    facts: state.facts,
    obligations: state.obligations,
    band: act.band,
  });
  const settled = settleObligations(state.obligations, act.author, act.label);
  const recorded = record(state, act, hearing, appraisal);
  const created = createObligations(rulesOf(state), {
    fact: recorded.fact.id,
    tick: state.tick,
    author: act.author,
    label: act.label,
    perceived: hearing.perceived,
  });
  const due = created.map((obligation) => {
    const reading = appraisal.realValences.find(({ id }) => id === obligation.debtor);
    return reading === undefined ? obligation : { ...obligation, valence: reading.valence };
  });
  return { hearing, appraisal, recorded, obligations: [...settled.pending, ...due] };
}

/** The walkers with `walker` added or replaced, by id. */
function withWalker(walkers: readonly Walker[], walker: Walker): Walker[] {
  return [...walkers.filter((each) => each.id !== walker.id), walker].sort((a, b) =>
    compareIds(a.id, b.id),
  );
}

/**
 * The destination of the act (5.6): a new goal keeps the effort already spent;
 * an exit makes the author one who is leaving; a cancelled leave (no exit
 * reachable) stops it leaving.
 */
function moveAuthor(state: SceneState, author: CharacterId, movement: MovementOutcome) {
  const { walkers, turns } = state;
  if (movement.kind === "STAY") {
    return { walkers, turns };
  }
  if (movement.kind === "CANCELLED") {
    const leaving = turns.leaving.filter((id) => id !== author);
    return { walkers: walkers.filter((each) => each.id !== author), turns: { ...turns, leaving } };
  }
  const progress = walkers.find((each) => each.id === author)?.progress ?? 0;
  const walker = { id: author, goal: movement.goal, progress };
  const exits = movement.goal.kind === "EXIT";
  return {
    walkers: withWalker(walkers, walker),
    turns: exits ? startLeaving(turns, author) : turns,
  };
}

/** The turns after the act: the counters and who reached its goal (simulation-model §11). */
function turnsAfter(state: SceneState, turns: TurnState, characters: readonly CharacterState[]) {
  return noteReachedGoals(afterAct(turns), state.characters, characters, presentIds(state));
}

/** The state after the act (5.2 to 5.6), at the same tick. */
function applyOutcome(state: SceneState, act: SceneAct, outcome: Outcome): SceneState {
  const { recorded, obligations } = outcome;
  const movement =
    privateApproach(state, act) ??
    movementOf({
      grid: gridOf(state),
      label: act.label,
      from: characterOf(state, act.author).cell,
      leaving: state.turns.leaving.includes(act.author),
      others: othersOf(state, act.author),
    });
  const moved = moveAuthor(state, act.author, movement);
  const next: SceneState = {
    ...state,
    characters: recorded.characters,
    facts: recorded.facts,
    walkers: moved.walkers,
    turns: turnsAfter(state, moved.turns, recorded.characters),
  };
  return withObligations(next, obligations);
}

/**
 * Who the act interests during its ticks (simulation-model §5.2): its author,
 * and each `DIRECT` listener it is addressed to (a target, or any `DIRECT`
 * listener of a `GROUP` act) or whose topic interests it.
 */
function interestedIn(state: SceneState, act: SceneAct, perceived: readonly Perceived[]) {
  const present = presentIds(state);
  const { targets, topic } = act.label;
  const hearers = perceived
    .filter((seen) => seen.perspective === "DIRECT")
    .filter((seen) => {
      const addressed = targets === "GROUP" || targets.includes(seen.id);
      return actInterests(characterOf(state, seen.id), topic, present, addressed);
    })
    .map((seen) => seen.id);
  return [act.author, ...hearers].sort(compareIds);
}

/** How the ticks of the act go (simulation-model §16 step 6). */
function planOf(state: SceneState, act: SceneAct, perceived: readonly Perceived[]): TickPlan {
  return {
    ticks: actTicks(rulesOf(state), act.label),
    pace: { kind: "ACT", interested: interestedIn(state, act, perceived) },
    lying: act.label.isFalse ? [act.author] : [],
  };
}

function listenersOf(hearing: Hearing): ActListener[] {
  return hearing.perceived.map(({ id, perspective, attention }, index) => {
    const tone = hearing.listeners[index]?.reading?.tone ?? null;
    return attention === undefined
      ? { id, perspective, tone }
      : { id, perspective, tone, attention };
  });
}

/** `ActResolved`, the `StatusChanged` of its deltas and, for a speech act, `RenderRequested`. */
function eventsOf(state: SceneState, act: SceneAct, outcome: Outcome): EngineEvent[] {
  const { fact, facts, characters } = outcome.recorded;
  const rules = rulesOf(state);
  const base = { tick: state.tick, fact: fact.id, band: fact.band, label: act.label };
  const resolved: EngineEvent = {
    kind: "ActResolved",
    ...base,
    author: act.author,
    ticks: actTicks(rules, act.label),
    interruption: isInterruption(state.obligations, state.facts, act.author),
    listeners: listenersOf(outcome.hearing),
  };
  const cause = { tick: state.tick, fact: fact.id, cause: "ACT" } as const;
  const changes = statusChanges(cause, [
    ...outcome.appraisal.deltas,
    ...outcome.recorded.commitmentDeltas,
  ]);
  if (!actEntry(rules, act.label.act).speech) {
    return [resolved, ...changes];
  }
  const speaker = characters.find((character) => character.id === act.author);
  const { topic } = act.label;
  const referenced = "fact" in topic ? topic.fact : undefined;
  const render: EngineEvent = {
    kind: "RenderRequested",
    ...base,
    speaker: act.author,
    listeners: outcome.hearing.perceived.map(({ id, perspective }) => ({ id, perspective })),
    knownFacts: speaker === undefined ? [] : knownFactsOf(speaker, facts, fact.id, referenced),
  };
  return [resolved, ...changes, render];
}

/**
 * Resolves the act of `act.author` at the decision point of `state.tick`
 * (simulation-model §16 step 5), with every draw on `drawer` (the drawer of
 * the tick). The state comes back with the act applied and the tick unchanged:
 * `plan` says how the ticks then advance.
 *
 * @returns the resolved act, or why the label is not a valid act here (an
 * invalid act draws nothing and changes nothing).
 * @throws RangeError if the author is not present.
 */
export function resolveSceneAct(
  drawer: Drawer,
  state: SceneState,
  act: SceneAct,
): Result<ResolvedAct, ActError> {
  const now = nowAt(state, state.tick);
  const valid = validateAct(act.label, {
    rules: rulesOf(state),
    grid: gridOf(state),
    noise: now.noise,
    author: characterOf(state, act.author),
    others: othersOf(state, act.author),
    facts: state.facts,
    obligations: state.obligations,
  });
  if (!valid.ok) {
    return err(valid.error);
  }
  const outcome = outcomeOf(drawer, state, act, now);
  return ok({
    state: applyOutcome(state, act, outcome),
    events: eventsOf(state, act, outcome),
    plan: planOf(state, act, outcome.hearing.perceived),
  });
}
