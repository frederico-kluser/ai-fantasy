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
  it("given an automatic run when the player takes the next decision then the menu opens and the clock stops", async () => {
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

    expect(screen.getByRole("status").textContent).toBe("A cena espera sua ação.");
    expect(screen.getByRole<HTMLButtonElement>("button", { name: "Enviar ato" }).disabled).toBe(
      false,
    );
    expect(screen.getByText("Tempo simulado 00:10")).toBeDefined();
    expect(step).toHaveBeenCalledTimes(2);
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
