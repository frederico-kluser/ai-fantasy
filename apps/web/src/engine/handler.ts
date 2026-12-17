/**
 * What the engine worker does with a message (overview §6): checks the
 * envelope, runs the engine and answers with the same id. Nothing here
 * throws: a bad request, a rejected input or an engine failure are answers.
 * Runs the same in the worker, in process and in the tests.
 */
import { dominantDrives, generateCast, type Cast, type Presets } from "@ai-fantasy/engine";
import { z } from "zod";

import { itemAt } from "./list.ts";
import { castProblem, checkSceneSetup } from "../playground/setup.ts";
import {
  engineRequestSchema,
  PROTOCOL_VERSION,
  problemsOf,
  type CastView,
  type EngineFailure,
  type EngineRequest,
  type EngineResponse,
} from "./protocol.ts";
import { SceneRunner } from "./scene.ts";

/** The generated cast as the site shows it (see {@link CastView}). */
export function castViewOf(cast: Cast): CastView {
  return {
    characters: cast.identities.map((identity, index) => {
      const draft = itemAt(cast.drafts.characters, index);
      return {
        id: identity.id,
        name: identity.name,
        dominantDrives: dominantDrives(itemAt(cast.characters, index).drives),
        associations: draft.associations.map((association) => ({
          tag: association.subject.tag,
          valence: association.valence,
        })),
      };
    }),
    relations: cast.characters.flatMap((character) =>
      character.bonds.map((bond) => ({
        from: character.id,
        to: bond.target,
        labels: [...bond.labels],
      })),
    ),
    drafts: {
      characters: cast.drafts.characters.map((draft) => ({
        ...draft,
        associations: draft.associations.map(({ subject, valence }) => ({
          subject: { ...subject },
          valence,
        })),
      })),
      bonds: cast.drafts.bonds.map(({ a, b, derived, draft }) => ({
        a,
        b,
        derived,
        draft: { ...draft, secrets: [...draft.secrets] },
      })),
    },
    hook: cast.hook === null ? null : { ...cast.hook },
  };
}

const idOnly = z.looseObject({ id: z.int().min(0) });

function failure(id: number | null, error: EngineFailure): EngineResponse {
  return { v: PROTOCOL_VERSION, id, ok: false, error };
}

function recordPresentation(
  request: Extract<EngineRequest, { kind: "recordText" }>,
  scene: SceneRunner,
): EngineResponse {
  const recorded = scene.recordText(request.conversationId, request.record);
  return recorded.ok
    ? {
        v: PROTOCOL_VERSION,
        id: request.id,
        ok: true,
        kind: request.kind,
        recorded: recorded.value,
      }
    : failure(request.id, recorded.error);
}

function answer(presets: Presets, request: EngineRequest, scene: SceneRunner): EngineResponse {
  const base = { v: PROTOCOL_VERSION, id: request.id, ok: true } as const;
  switch (request.kind) {
    case "recordText":
      return recordPresentation(request, scene);
    case "startScene": {
      const opened = scene.start(request.setup, request.options);
      return opened.ok
        ? { ...base, kind: request.kind, opened: opened.value }
        : failure(request.id, opened.error);
    }
    case "stepScene": {
      const advanced = scene.step(request.input);
      return advanced.ok
        ? { ...base, kind: request.kind, update: advanced.value }
        : failure(request.id, advanced.error);
    }
    case "generateCast": {
      const generated = generateCast(presets, request.input, request.seeds);
      return generated.ok
        ? { ...base, kind: request.kind, cast: castViewOf(generated.value.cast) }
        : failure(request.id, {
            code: "CAST_REJECTED",
            problems: generated.error.map(castProblem),
          });
    }
    case "checkSetup": {
      const checked = checkSceneSetup(presets, request.setup);
      return checked.ok
        ? { ...base, kind: request.kind, review: checked.value }
        : failure(request.id, { code: "SETUP_REJECTED", problems: checked.error });
    }
  }
}

/**
 * Answers one message of the site.
 *
 * @returns the answer with the request's id: a value, or a failure with code
 * `BAD_REQUEST` (the envelope is wrong; `id` is `null` if it had no valid id),
 * `CAST_REJECTED`, `SETUP_REJECTED`, `STEP_REJECTED` or `WORKER_FAILED` (the engine threw).
 */
export function handleRequest(
  presets: Presets,
  message: unknown,
  scene = new SceneRunner(presets),
): EngineResponse {
  const request = engineRequestSchema.safeParse(message);
  if (!request.success) {
    const id = idOnly.safeParse(message);
    const problems = problemsOf(request.error);
    return failure(id.success ? id.data.id : null, { code: "BAD_REQUEST", problems });
  }
  try {
    return answer(presets, request.data, scene);
  } catch (thrown) {
    const message = thrown instanceof Error ? thrown.message : String(thrown);
    return failure(request.data.id, { code: "WORKER_FAILED", problems: [{ path: "", message }] });
  }
}

/** A handler that keeps the same session for all requests on its port. */
export function createEngineHandler(presets: Presets): (message: unknown) => EngineResponse {
  const scene = new SceneRunner(presets);
  return (message) => handleRequest(presets, message, scene);
}
