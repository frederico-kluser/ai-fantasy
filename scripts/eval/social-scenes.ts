/** Materializes paired, autonomous openings from the historical fixture catalog. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { castInputSchema, sceneSetupSchema, timeGapSchema } from "@ai-fantasy/engine";
import { z } from "zod";

import { readScenes, type GoldenScene } from "./scenes.ts";

const DAY_STATE = castInputSchema.shape.characters.element.shape.dayState.unwrap();
const pos = z.strictObject({ x: z.int(), y: z.int() });
const index = z.int().nonnegative();
const variant = z.discriminatedUnion("kind", [
  z.strictObject({
    kind: z.literal("POSITION"),
    characters: z.array(index).nonempty(),
    a: z.array(pos),
    b: z.array(pos),
  }),
  z.strictObject({ kind: z.literal("TOGETHER"), characters: z.array(index).min(2) }),
  z.strictObject({ kind: z.literal("DAY_STATE"), character: index, a: DAY_STATE, b: DAY_STATE }),
]);
const definition = z.strictObject({
  id: z.string().regex(/^S0[1-8]$/u),
  source: z.string(),
  change: variant,
  extra: castInputSchema.shape.characters.element.optional(),
  control: z.string().min(1),
});
const manifest = z.strictObject({ version: z.literal(1), pairs: z.array(definition).length(8) });
type Definition = z.output<typeof definition>;
type Side = "a" | "b";

const CONFIG = new URL("../../eval/social/scenes/openings.json", import.meta.url);
const AUTONOMOUS = { player: null, control: "AUTO" } as const;

/** The two independent opening fixtures of a social comparison. */
export interface SocialPair {
  readonly id: string;
  readonly source: string;
  readonly a: GoldenScene;
  readonly b: GoldenScene;
  readonly control: string;
}

function moveParticipants(
  setup: GoldenScene["setup"],
  change: Extract<Definition["change"], { kind: "POSITION" }>,
  side: Side,
) {
  const positions = [...setup.positions];
  assert(
    change[side].length === change.characters.length,
    "position variants must cover the same cast",
  );
  for (const [i, id] of change.characters.entries()) {
    assert(id < setup.cast.characters.length, "position must refer to a cast member");
    positions[id] = change[side][i] ?? null;
  }
  return { ...setup, positions };
}

function overrideOpening(
  setup: GoldenScene["setup"],
  change: Definition["change"],
  side: Side,
): GoldenScene["setup"] {
  if (change.kind === "POSITION") {
    return moveParticipants(setup, change, side);
  }
  if (change.kind === "DAY_STATE") {
    assert(
      change.character < setup.cast.characters.length,
      "day state must refer to a cast member",
    );
    const characters = setup.cast.characters.map((each, id) =>
      id === change.character ? { ...each, dayState: change[side] } : each,
    );
    return { ...setup, cast: { ...setup.cast, characters } };
  }
  return setup;
}

function continuation(
  source: GoldenScene,
  change: Definition["change"],
  side: Side,
): GoldenScene["next"] {
  if (change.kind !== "TOGETHER") {
    return undefined;
  }
  const next = source.next;
  assert(next !== undefined, "the reunion control needs a source continuation");
  const gap = timeGapSchema.parse({
    hours: next.gap.hours,
    together: side === "a" ? [] : [change.characters],
  });
  return {
    ...next,
    gap,
    setup: { ...next.setup, ...AUTONOMOUS },
    script: { inputs: [], autoSteps: 12 },
  };
}

function opening(
  source: GoldenScene,
  def: Definition,
  seeds: GoldenScene["setup"]["seeds"],
  side: Side,
): GoldenScene {
  const base = source.setup;
  const characters =
    def.extra === undefined ? base.cast.characters : [...base.cast.characters, def.extra];
  const cast = castInputSchema.parse({ ...base.cast, characters });
  const setup = overrideOpening({ ...base, ...AUTONOMOUS, seeds, cast }, def.change, side);
  return {
    ...source,
    id: `${def.id}-${side}`,
    setup,
    next: continuation(source, def.change, side),
    script: { inputs: [], autoSteps: 40 },
  };
}

/** Build scenarios in stable ID order with the same seed pair in each comparison. */
export function materializeSocialPairs(castSeed: number, sceneSeed: number): SocialPair[] {
  const raw: unknown = JSON.parse(readFileSync(CONFIG, "utf8"));
  const { pairs } = manifest.parse(raw);
  assert(
    new Set(pairs.map(({ id }) => id)).size === pairs.length,
    "social scene IDs must be unique",
  );
  const seeds = sceneSetupSchema.shape.seeds.parse({ castSeed, sceneSeed });
  const scenes = new Map(readScenes().map((each) => [each.id, each]));
  return [...pairs]
    .sort((one, other) => (one.id < other.id ? -1 : one.id > other.id ? 1 : 0))
    .map((def) => {
      const source = scenes.get(def.source);
      assert(source !== undefined, `missing scene source ${def.source}`);
      return {
        id: def.id,
        source: def.source,
        a: opening(source, def, seeds, "a"),
        b: opening(source, def, seeds, "b"),
        control: def.control,
      };
    });
}
