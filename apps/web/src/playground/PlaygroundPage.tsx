/**
 * The manual playground (overview §6, presets §10.1): the form, the cast
 * generated in the engine worker, and the review sheet of a setup the engine
 * accepted. Every text — names included — is rendered as text.
 */
import type { PremiseRequest, PremiseResponse } from "@ai-fantasy/ai";
import type { RngSeeds } from "@ai-fantasy/engine";
import { useReducer, useState, type Dispatch, type JSX } from "react";

import type { EngineAnswer, EngineClient } from "../engine/client.ts";
import type { Problem, SetupReview } from "../engine/protocol.ts";
import { BondFields } from "./BondFields.tsx";
import { CastFields } from "./CastFields.tsx";
import { useFocus } from "./fields.tsx";
import { GeneratedCast } from "./GeneratedCast.tsx";
import {
  castInputOf,
  formProblems,
  initialPlayground,
  sceneSetupOf,
  type PlaygroundState,
} from "./model.ts";
import { PositionFields } from "./PositionFields.tsx";
import { prefillPlayground } from "./premise/prefill.ts";
import { PremiseForm } from "./premise/PremiseForm.tsx";
import { playgroundReducer, type PlaygroundAction } from "./reducer.ts";
import { ReviewSheet, type SceneLaunch } from "./ReviewSheet.tsx";
import { SceneFields, SeedFields } from "./SceneFields.tsx";
import type { SceneSetup } from "./setup.ts";
import { randomSeed } from "./values.ts";

interface Props {
  readonly engine: EngineClient;
  /** The seeds to start with; new random seeds when left out. */
  readonly seeds?: RngSeeds | undefined;
  readonly launch?: SceneLaunch | undefined;
}

interface Confirmed {
  readonly setup: SceneSetup;
  readonly review: SetupReview;
}

function startOf(seeds: RngSeeds | undefined): PlaygroundState {
  return initialPlayground(seeds ?? { castSeed: randomSeed(), sceneSeed: randomSeed() });
}

/** Runs one engine request for the form: first what the form lacks, then the engine's answer. */
function useEngineRun() {
  const [problems, setProblems] = useState<readonly Problem[]>([]);
  const [busy, setBusy] = useState(false);
  const run = async <T,>(
    state: PlaygroundState,
    ask: () => Promise<EngineAnswer<T>>,
    done: (value: T) => void,
  ) => {
    const missing = formProblems(state);
    setProblems(missing);
    if (missing.length > 0) {
      return;
    }
    setBusy(true);
    const answer = await ask();
    setBusy(false);
    setProblems(answer.ok ? [] : answer.error.problems);
    if (answer.ok) {
      done(answer.value);
    }
  };
  return { problems, busy, run };
}

/** What the page does with the engine: generate the cast and check the setup. */
function useEngineActions(
  engine: EngineClient,
  state: PlaygroundState,
  dispatch: Dispatch<PlaygroundAction>,
) {
  const { problems, busy, run } = useEngineRun();
  const [confirmed, setConfirmed] = useState<Confirmed | null>(null);
  const generate = (again: boolean) => {
    const attempt = again ? state.attempt + 1 : state.attempt;
    const input = castInputOf({ ...state, attempt });
    return run(
      state,
      () => engine.generateCast(input, state.seeds),
      (view) => {
        dispatch({ type: "generated", view, attempt, revision: state.revision });
      },
    );
  };
  const review = (candidate = state) => {
    const setup = sceneSetupOf(candidate);
    return run(
      candidate,
      () => engine.checkSetup(setup),
      (value) => {
        setConfirmed({ setup, review: value });
      },
    );
  };
  const [cameBack, setCameBack] = useState(false);
  const back = () => {
    setCameBack(true);
    setConfirmed(null);
  };
  return { problems, busy, confirmed, cameBack, generate, review, back };
}

function Problems({ problems }: { readonly problems: readonly Problem[] }): JSX.Element | null {
  if (problems.length === 0) {
    return null;
  }
  return (
    <div role="alert" className="problems">
      <p>Revise a ficha:</p>
      <ul>
        {problems.map((problem, index) => (
          <li key={index}>{problem.message}</li>
        ))}
      </ul>
    </div>
  );
}

function GenerateButton(props: {
  readonly generated: boolean;
  readonly busy: boolean;
  readonly onGenerate: (again: boolean) => void;
}): JSX.Element {
  return (
    <button
      type="button"
      disabled={props.busy}
      onClick={() => {
        props.onGenerate(props.generated);
      }}
    >
      {props.generated ? "Sortear de novo" : "Gerar elenco"}
    </button>
  );
}

interface ManualProps {
  readonly state: PlaygroundState;
  readonly dispatch: Dispatch<PlaygroundAction>;
  readonly actions: ReturnType<typeof useEngineActions>;
  readonly unavailable: boolean;
}

function ManualPlayground({ state, dispatch, actions, unavailable }: ManualProps): JSX.Element {
  const heading = useFocus<HTMLHeadingElement>(actions.confirmed, actions.cameBack);
  return (
    <form
      aria-labelledby="playground-heading"
      inert={unavailable}
      onSubmit={(event) => {
        event.preventDefault();
        void actions.review();
      }}
    >
      <h2 id="playground-heading" ref={heading} tabIndex={-1}>
        Playground manual
      </h2>
      <SeedFields state={state} dispatch={dispatch} />
      <SceneFields state={state} dispatch={dispatch} />
      <CastFields state={state} dispatch={dispatch} />
      <BondFields state={state} dispatch={dispatch} />
      <GenerateButton
        generated={state.generated !== null}
        busy={actions.busy}
        onGenerate={(again) => void actions.generate(again)}
      />
      <GeneratedCast state={state} dispatch={dispatch} />
      <PositionFields state={state} dispatch={dispatch} />
      <Problems problems={actions.problems} />
      <p role="status">{actions.busy ? "O motor está trabalhando…" : ""}</p>
      <button type="submit" disabled={actions.busy}>
        Revisar ficha
      </button>
    </form>
  );
}

interface PremiseSelection {
  readonly input: PremiseRequest;
  readonly result: PremiseResponse;
}

function premiseReviewProps(selection: PremiseSelection | null) {
  if (selection === null) {
    return {};
  }
  const { input, result } = selection;
  const flags = result.outcome === "DRAFT" ? result.draft.lowConfidence : [];
  return { flags, options: { premise: input.premise, systemOneCalls: result.records } };
}

function usePremiseSelection(
  state: PlaygroundState,
  dispatch: Dispatch<PlaygroundAction>,
  review: (candidate: PlaygroundState) => Promise<void>,
) {
  const [busy, setBusy] = useState(false);
  const [selection, setSelection] = useState<PremiseSelection | null>(null);
  const onRead = (input: PremiseRequest, result: PremiseResponse) => {
    setSelection({ input, result });
    if (result.outcome === "DRAFT") {
      dispatch({ type: "loadPremise", draft: result.draft });
      void review(prefillPlayground(state, result.draft));
    }
  };
  return { selection, busy, setBusy, onRead };
}

/** Edits a playground by hand or starts it from the SOM's suggested presets. */
export function PlaygroundPage({ engine, seeds, launch }: Props): JSX.Element {
  const [state, dispatch] = useReducer(playgroundReducer, seeds, startOf);
  const actions = useEngineActions(engine, state, dispatch);
  const premise = usePremiseSelection(state, dispatch, actions.review);
  if (actions.confirmed !== null) {
    return (
      <ReviewSheet
        {...actions.confirmed}
        {...premiseReviewProps(premise.selection)}
        onBack={actions.back}
        launch={launch}
      />
    );
  }
  return (
    <>
      <PremiseForm
        castSeed={state.seeds.castSeed}
        initial={premise.selection?.input}
        busy={premise.busy}
        unavailable={actions.busy}
        onBusy={premise.setBusy}
        onRead={premise.onRead}
      />
      <ManualPlayground
        state={state}
        dispatch={dispatch}
        actions={actions}
        unavailable={premise.busy}
      />
    </>
  );
}
