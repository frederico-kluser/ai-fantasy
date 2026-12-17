/** Moves only presentation between the engine worker and the local text route. */
import {
  buildStagingPackage,
  type EarlierLine,
  type TextRenderRecord,
  type TextRenderRequest,
} from "@ai-fantasy/ai";
import {
  recordAiCall,
  type CharacterIdentity,
  type SceneState,
  type Session,
  type StepResult,
} from "@ai-fantasy/engine";

import type { PlayerLinePresentation } from "../../engine/player-line-protocol.ts";
import type { ScenePresentation } from "../../engine/session-protocol.ts";
import { displayName } from "../../playground/labels.ts";
import { shortSpeech, stagingBudget, stagingIdentities, stagingLines } from "./history.ts";

/** The presentation data kept for one live conversation. */
export class SceneStaging {
  private pending: TextRenderRequest | null = null;
  private readonly heard: EarlierLine[];
  private spentUsd: number;
  private readonly identities: readonly CharacterIdentity[];
  private readonly conversationId = crypto.randomUUID();
  private readonly place: string;
  private readonly premise: string;

  constructor(session: Session, place: string, display: ScenePresentation) {
    this.identities = stagingIdentities(display.cast);
    this.place = place;
    this.premise = display.premise ?? "";
    this.heard = stagingLines(display.transcript);
    this.spentUsd = stagingBudget(session.log, session.steps).spentUsd;
  }

  /** The next engine decision waits until the current presentation is recorded. */
  get awaitingText(): boolean {
    return this.pending !== null;
  }

  /** Includes a charge once when recording the model call that incurred it. */
  charge(costUsd: unknown): void {
    if (typeof costUsd === "number" && Number.isFinite(costUsd) && costUsd >= 0) {
      this.spentUsd = Math.min(this.spentUsd + costUsd, Number.MAX_VALUE);
    }
  }

  /** The next line to stage using the speaker's state at its decision point. */
  request(
    before: SceneState,
    result: StepResult,
    playerLine?: PlayerLinePresentation,
  ): TextRenderRequest | null {
    this.pending = null;
    const event = result.events.find((entry) => entry.kind === "RenderRequested");
    if (event === undefined) {
      return null;
    }
    if (playerLine?.fact === event.fact) {
      const name = this.identities.find(({ id }) => id === event.speaker)?.name ?? "";
      this.heard.push({
        fact: event.fact,
        name: displayName(name, event.speaker),
        fala: shortSpeech(playerLine.line),
        gesto: "",
      });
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
    this.charge(costUsd);
    this.pending = null;
    return recordAiCall(session, "textModel", { ...presentation, package: staging });
  }
}
