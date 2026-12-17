/**
 * Public part of the scene module (overview §3.1 and §3.2, simulation-model
 * §16): the setup and creation of a scene, its state and hashes, the inputs
 * and events of a step, and `step` itself.
 */
export { createScene, type SceneCreation, type SceneError, type SetupIssue } from "./create.ts";
export {
  EVENT_KINDS,
  knownFactsOf,
  RENDER_FACTS_MAX,
  type ActListener,
  type ActResolved,
  type CharacterLeft,
  type EngineEvent,
  type KnownFactView,
  type RenderRequested,
  type SceneEnded,
  type Silence,
  type StatusChanged,
} from "./events.ts";
export {
  actLabelSchema,
  engineInputSchema,
  INPUT_KINDS,
  topicSchema,
  type ControlMode,
  type DrawModeInput,
  type EngineInput,
} from "./input.ts";
export { sceneSetupSchema, type SceneSetup, type SceneSetupData } from "./setup.ts";
export {
  dynamicOf,
  sceneHash,
  worldHash,
  type Awaiting,
  type SceneDynamic,
  type SceneState,
  type SceneWorld,
  type Walker,
} from "./state.ts";
export { step, stepWithTrace, type AwaitedInput, type StepError, type StepResult } from "./step.ts";
export type {
  CandidateTrace,
  ChoiceTrace,
  DecisionTrace,
  ObservedStep,
  TurnTrace,
} from "./trace.ts";
export { traceFor, type ObservedAct, type PerspectiveTrace } from "./trace-projection.ts";
export { departureInputOf, turnInputOf } from "./view.ts";
