import assert from "node:assert/strict";

import {
  advanceSession,
  directedDeficit,
  fork,
  loadPresets,
  parseSessionLog,
  replay,
  sceneHash,
  serializeSessionLog,
  toCharacterId,
  turnInputOf,
  urges,
  URGE_THRESHOLD,
  type CharacterState,
  type SceneState,
} from "@ai-fantasy/engine";
import { describe, expect, it } from "vitest";

import { readScenes } from "./scenes.ts";
import { runScene, valueOf, type PlayedSlice } from "./run.ts";
import { symbolicTranscript } from "./transcript.ts";

const presets = valueOf(loadPresets(), "catálogos");
const scenes = readScenes();
const FIRST = valueOf(toCharacterId(0), "primeiro personagem");
const SECOND = valueOf(toCharacterId(1), "segundo personagem");

function required<T>(data: T | undefined): T {
  assert(
    data !== undefined,
    "Erro: a cena ou o estado esperado está ausente — Solução: confira a fixture.",
  );
  return data;
}

async function played(id: string): Promise<readonly PlayedSlice[]> {
  return runScene(presets, required(scenes.find((scene) => scene.id === id)));
}

async function firstSlice(id: string): Promise<PlayedSlice> {
  return required((await played(id))[0]);
}

async function scriptedOpening(id: string): Promise<PlayedSlice> {
  const scene = required(scenes.find((candidate) => candidate.id === id));
  return required(
    (await runScene(presets, { ...scene, script: { ...scene.script, autoSteps: 0 } }))[0],
  );
}

function takeNpcTurn(slice: PlayedSlice, id: number) {
  const eligible = urges(turnInputOf(slice.session.state)).filter(
    ({ urge }) => urge >= URGE_THRESHOLD,
  );
  const index = eligible.findIndex((entrant) => entrant.id === id);
  assert(index >= 0, "Expected the scripted debtor to be eligible for the draw");
  const forced = valueOf(
    advanceSession(slice.session, {
      kind: "FORCE_DRAW",
      selector: { kind: "PURPOSE", purpose: "TURN_ACTOR" },
      outcome: index,
    }),
    "seleção do devedor",
  );
  return valueOf(advanceSession(forced.session, null), "resposta do devedor").result.events;
}

async function cabinWithSuccessfulDeparture(): Promise<PlayedSlice> {
  const scene = required(scenes.find(({ id }) => id === "17-saida-da-cabine"));
  return required(
    (
      await runScene(presets, {
        ...scene,
        script: {
          inputs: [
            {
              kind: "FORCE_DRAW",
              selector: { kind: "PURPOSE", purpose: "LEAVE_DECISION", target: FIRST },
              outcome: 1,
            },
            ...scene.script.inputs,
          ],
          autoSteps: 120,
        },
      })
    )[0],
  );
}

function character(state: SceneState, id: number): CharacterState {
  return required(state.characters.find((each) => each.id === id));
}

function acts(slice: PlayedSlice) {
  return slice.events.filter((event) => event.kind === "ActResolved");
}

function deltasOf(slice: PlayedSlice, id: number) {
  return slice.events
    .filter((event) => event.kind === "StatusChanged")
    .filter(({ character }) => character === id)
    .flatMap(({ deltas }) => deltas);
}

describe("golden evaluation scenes", () => {
  it("given the scene configs when validating then each of the five settings has four distinct scenes", () => {
    const ids = new Set(scenes.map(({ id }) => id));
    const counts = Map.groupBy(scenes, ({ setting }) => setting);

    expect(ids.size).toBe(20);
    expect(
      Object.fromEntries([...counts].map(([setting, group]) => [setting, group.length])),
    ).toEqual({
      tavern: 4,
      kitchen: 4,
      forest: 4,
      office: 4,
      spacecraft: 4,
    });
  });

  it.each(scenes)(
    "given $id with fake AI when playing then the symbolic transcript matches the gold",
    async (scene) => {
      const slices = await runScene(presets, scene);

      await expect(symbolicTranscript(slices)).toMatchFileSnapshot(
        `../../eval/golden/${scene.id}.golden.jsonl`,
      );
    },
  );
});

describe("mechanics exercised by the golden scenes", () => {
  it("given a welcome flirt when the touch is read as seductive then attraction rises and desire falls", async () => {
    const slice = await firstSlice("01-convite-no-balcao");

    expect(acts(slice)[0]).toMatchObject({ label: { act: "TOUCH", tone: "SEDUCTIVE" } });
    expect(deltasOf(slice, SECOND)).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ kind: "BOND", axis: "attraction", delta: 320 }),
        expect.objectContaining({ kind: "DRIVE", drive: "desire", delta: -640 }),
      ]),
    );
  });

  it("given the same playful tease when addressed to a friend or a rival then it changes joy or anger respectively", async () => {
    const friends = await firstSlice("02-brinde-atravessado");
    const rivals = await firstSlice("15-mesma-piada");

    expect(deltasOf(friends, SECOND)).toContainEqual(
      expect.objectContaining({ emotion: "joy", delta: 640 }),
    );
    expect(deltasOf(rivals, SECOND)).toContainEqual(
      expect.objectContaining({ emotion: "anger", delta: 631 }),
    );
  });

  it("given an unpaid debt when the creditor confronts the debtor then the accusation names the debt and the debtor answers the request", async () => {
    const slice = await scriptedOpening("03-ultima-moeda");

    expect(slice.opening.facts[0]).toMatchObject({ event: "lent_not_repaid", offenders: [SECOND] });
    expect(
      acts(slice)
        .slice(0, 2)
        .map(({ label }) => label),
    ).toMatchObject([
      { act: "ACCUSE", topic: { type: "EVENT", fact: 0 }, targets: [SECOND] },
      { act: "REQUEST", object: "MONEY", targets: [SECOND] },
    ]);
    expect(takeNpcTurn(slice, SECOND)).toContainEqual(
      expect.objectContaining({ author: SECOND, band: "REFUSE" }),
    );
  });

  it("given a secret told in a whisper when the intended listener hears it then the bystander only has a fragment of the new act", async () => {
    const slice = await firstSlice("07-carta-em-voz-baixa");
    const memories = slice.session.state.characters.map(({ memories }) => memories[0]);

    expect(memories).toMatchObject([
      { fact: 0, perspective: "DIRECT" },
      { fact: 0, perspective: "TOLD" },
      { fact: 1, perspective: "FRAGMENT" },
    ]);
  });

  it("given three days apart or together when the friends reunite then longing grows only after separation", async () => {
    const apart = required((await played("05-tres-dias-fora"))[1]);
    const together = required((await played("06-mesmo-teto"))[1]);

    expect(directedDeficit(character(apart.opening, FIRST).drives, "intimacy", SECOND)).toBe(1500);
    expect(directedDeficit(character(together.opening, FIRST).drives, "intimacy", SECOND)).toBe(0);
  });

  it("given the reunion's retained secret when replaying the new slice then the memory and final hash survive", async () => {
    const reunion = required((await played("05-tres-dias-fora"))[1]);
    const log = valueOf(
      parseSessionLog(serializeSessionLog(reunion.session.log)),
      "JSONL do reencontro",
    );
    const replayed = valueOf(replay(presets, log), "replay do reencontro");

    expect(character(reunion.opening, FIRST).memories[0]).toMatchObject({
      fact: 0,
      fidelity: 7837,
    });
    expect(sceneHash(replayed.state)).toBe(sceneHash(reunion.session.state));
  });

  it("given fear of the forest when the setting has the matching tag then perceived threat rises", async () => {
    const forest = await firstSlice("09-sombra-entre-arvores");
    const water = await firstSlice("11-clareira-junto-a-agua");

    expect(character(forest.session.state, SECOND).threat).toBe(5400);
    expect(character(water.session.state, SECOND).threat).toBe(2400);
  });

  it("given the trusted father when he stands next to his daughter then his presence eases the threat", async () => {
    const near = await firstSlice("10-meu-pai-esta-aqui");

    expect(character(near.session.state, SECOND)).toMatchObject({
      threat: 3245,
      drives: { deficits: { physical_safety: 878 } },
    });
  });

  it("given an NPC-only scene when it progresses then multiple NPCs address one another", async () => {
    const slice = await firstSlice("04-mesa-sem-jogador");
    const exchanges = acts(slice);
    const authors = new Set(exchanges.map(({ author }) => author));

    expect(slice.opening.world.player).toBeNull();
    expect(authors.size).toBeGreaterThanOrEqual(2);
    expect(
      exchanges.some(({ label, listeners }) =>
        listeners.some(
          ({ id, perspective }) =>
            perspective === "DIRECT" &&
            authors.has(id) &&
            (label.targets === "GROUP" || label.targets.includes(id)),
        ),
      ),
    ).toBe(true);
  });

  it("given an urgent bladder near the exit when the departure draw succeeds then the NPC leaves and the scene ends", async () => {
    const slice = await cabinWithSuccessfulDeparture();
    const rested = await firstSlice("18-turno-sem-pressa");
    const departure = required(
      slice.session.log.entries.find(
        (entry) =>
          entry.kind === "draw" &&
          entry.draw.purpose === "LEAVE_DECISION" &&
          entry.draw.target === FIRST &&
          entry.draw.outcome === 1,
      ),
    );
    const before = valueOf(
      fork(presets, slice.session.log, departure.step - 1),
      "passo anterior à saída",
    );
    const bladder = character(before.state, FIRST).body.bladder;

    expect(bladder).toBeGreaterThanOrEqual(7500);
    expect(bladder).toBeLessThan(9000);
    expect(slice.events.slice(-2)).toMatchObject([
      { kind: "CharacterLeft", character: FIRST, cell: 10 },
      { kind: "SceneEnded", reason: "ALONE" },
    ]);
    expect(rested.session.state.characters).toHaveLength(2);
  });
});
