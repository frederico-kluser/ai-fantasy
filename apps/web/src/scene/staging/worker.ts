/** Moves only presentation between the engine worker and the local text route. */
import {
  buildStagingPackage,
  type EarlierLine,
  type TextRenderRecord,
  type TextRenderRequest,
} from "@ai-fantasy/ai";
import {
  recordAiCall,
  validateCast,
  type CharacterId,
  type CharacterIdentity,
  type Presets,
  type SceneState,
  type Session,
  type StepResult,
} from "@ai-fantasy/engine";

import type { SceneLaunchOptions } from "../../engine/scene-launch-options.ts";
import type { SceneSetup } from "../../playground/setup.ts";

function identitiesOf(setup: SceneSetup, presets: Presets): readonly CharacterIdentity[] {
  const cast = validateCast(presets, setup.cast);
  return cast.ok
    ? cast.value.characters.map(({ identity, archetype }, index) => ({
        // The validated cast has at most eight members, numbered by index.
        id: index as CharacterId,
        archetype,
        ...identity,
      }))
    : [];
}

/** The presentation data kept for one live conversation. */
export class SceneStaging {
  private pending: TextRenderRequest | null = null;
  private readonly heard: EarlierLine[] = [];
  private spentUsd: number;
  private readonly identities: readonly CharacterIdentity[];
  private readonly conversationId = crypto.randomUUID();
  private readonly place: string;
  private readonly premise: string;

  constructor(setup: SceneSetup, presets: Presets, options?: SceneLaunchOptions) {
    this.identities = identitiesOf(setup, presets);
    this.place = setup.place;
    this.premise = options?.premise ?? "";
    this.spentUsd = (options?.systemOneCalls ?? []).reduce((total, { costUsd }) => {
      const charge = typeof costUsd === "number" && costUsd >= 0 ? costUsd : 0;
      return Math.min(total + charge, Number.MAX_VALUE);
    }, 0);
  }

  /** The next engine decision waits until the current presentation is recorded. */
  get awaitingText(): boolean {
    return this.pending !== null;
  }

  /** The next line to stage using the speaker's state at its decision point. */
  request(before: SceneState, result: StepResult): TextRenderRequest | null {
    this.pending = null;
    const event = result.events.find((entry) => entry.kind === "RenderRequested");
    if (event === undefined) {
      return null;
    }
    const staged = buildStagingPackage({
      state: before,
      event,
      events: result.events,
      identities: this.identities,
      place: this.place,
      premise: this.premise,
      recentLines: this.heard,
    });
    if (!staged.ok) {
      return null;
    }
    const request = {
      ...staged.value,
      conversationId: this.conversationId,
      spentUsd: this.spentUsd,
    };
    this.pending = request;
    return request;
  }

  /** Records the line exactly once if it belongs to the act currently being staged. */
  record(session: Session, conversationId: string, presentation: TextRenderRecord): Session | null {
    const pending = this.pending;
    if (
      pending === null ||
      conversationId !== this.conversationId ||
      pending.fact !== presentation.fact
    ) {
      return null;
    }
    const { fact, line, costUsd } = presentation;
    const staging = pending.package;
    this.heard.push({ fact: fact as EarlierLine["fact"], name: staging.speaker.name, ...line });
    this.spentUsd += costUsd;
    this.pending = null;
    return recordAiCall(session, "textModel", { ...presentation, package: staging });
  }
}
