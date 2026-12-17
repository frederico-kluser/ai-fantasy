import { act, fireEvent, render, renderHook, screen } from "@testing-library/react";
import { describe, expect, it, onTestFinished, vi } from "vitest";

import { aSetup, inProcessEngine, valueOf } from "../../test/support.ts";
import type { EngineClient } from "../engine/client.ts";
import type { SetupReview } from "../engine/protocol.ts";
import type { SceneSetup } from "../playground/setup.ts";
import { ScenePage } from "./ScenePage.tsx";
import { useSceneRun } from "./useSceneRun.ts";

const SETUP = aSetup({
  player: 1,
  positions: [
    { x: 1, y: 1 },
    { x: 2, y: 1 },
  ],
});

function Screen({
  engine,
  review,
}: {
  readonly engine: EngineClient;
  readonly review: SetupReview;
}) {
  const run = useSceneRun(engine);
  return (
    <>
      <button type="button" onClick={() => void run.start(SETUP, review)}>
        Abrir
      </button>
      <ScenePage run={run} />
    </>
  );
}

async function advancePlayback(milliseconds: number): Promise<void> {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(milliseconds);
  });
}

function openable(engine = inProcessEngine()) {
  return {
    engine,
    getReview: async (setup: SceneSetup = SETUP) => valueOf(await engine.checkSetup(setup)),
  };
}

describe("live scene", () => {
  it("given an automatic run when the player takes the next decision then free input opens and the clock stops", async () => {
    const { engine, getReview } = openable();
    const review = await getReview();
    const step = vi.spyOn(engine, "stepScene");
    render(<Screen engine={engine} review={review} />);
    fireEvent.click(screen.getByRole("button", { name: "Abrir" }));
    const auto = await screen.findByRole("button", { name: "Reproduzir automaticamente" });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    onTestFinished(() => {
      vi.useRealTimers();
    });
    fireEvent.click(auto);

    await advancePlayback(700);
    await advancePlayback(700);
    await advancePlayback(2100);
    const clockText = /^Tempo simulado \d+:\d{2}$/u;
    const pausedTime = screen.getByText(clockText).textContent;
    const pausedCalls = step.mock.calls.length;

    expect(screen.getByRole("status").textContent).toBe("A cena espera sua ação.");
    expect(screen.getByRole<HTMLButtonElement>("button", { name: "Enviar fala" }).disabled).toBe(
      false,
    );
    expect(pausedCalls).toBeGreaterThan(0);
    await advancePlayback(2100);
    expect(screen.getByText(clockText).textContent).toBe(pausedTime);
    expect(step).toHaveBeenCalledTimes(pausedCalls);
  });

  it("given two synchronous requests when the scene is waiting on a step then the worker receives only one", async () => {
    const { engine, getReview } = openable();
    const review = await getReview();
    const sent = vi.spyOn(engine, "stepScene");
    const { result } = renderHook(() => useSceneRun(engine));
    await act(async () => {
      await result.current.start(SETUP, review);
    });

    await act(async () => {
      await Promise.all([result.current.step(null), result.current.step(null)]);
    });

    expect(sent).toHaveBeenCalledExactlyOnceWith(null);
  });

  it("given a 6500 bp reading when sending a line then confirmation appears before any act", async () => {
    const { engine, getReview } = openable();
    const review = await getReview();
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        Response.json({
          outcome: "READ",
          record: null,
          reading: {
            act: "GREET",
            candidate: {
              act: "GREET",
              tone: "WARM",
              targets: [0],
              topic: { type: "SMALL_TALK" },
              intensity: 3000,
              volume: "NORMAL",
              isFalse: false,
            },
            confidence: 6500,
            needsConfirmation: false,
            gaps: [],
            answers: {},
          },
        }),
      ),
    );
    onTestFinished(() => {
      vi.unstubAllGlobals();
    });
    render(<Screen engine={engine} review={review} />);
    fireEvent.click(screen.getByRole("button", { name: "Abrir" }));
    fireEvent.click(await screen.findByRole("button", { name: "Tomar a vez" }));
    fireEvent.change(await screen.findByLabelText("Sua fala"), { target: { value: "Bom dia?" } });
    fireEvent.click(screen.getByRole("button", { name: "Enviar fala" }));

    const tag = await screen.findByText("Entendido como");

    expect({
      tag: tag.textContent,
      time: screen.getByText("Tempo simulado 00:00").textContent,
    }).toEqual({ tag: "Entendido como", time: "Tempo simulado 00:00" });
  });

  it("given a running scene when opening the inspector then it shows the status layers of the first character", async () => {
    const { engine, getReview } = openable();
    render(<Screen engine={engine} review={await getReview()} />);
    fireEvent.click(screen.getByRole("button", { name: "Abrir" }));
    fireEvent.click(await screen.findByRole("button", { name: "Abrir inspetor" }));

    const character = await screen.findByLabelText<HTMLSelectElement>("Personagem no inspetor");

    expect([
      character.value,
      screen.getByText("Corpo").tagName,
      screen.getByText("Laços").tagName,
    ]).toStrictEqual(["0", "SUMMARY", "SUMMARY"]);
  });
});
