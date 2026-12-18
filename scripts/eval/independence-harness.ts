/**
 * Harness of the independence control (BASE-05): trap adapters that fail if
 * consulted, fake narrators swapped during replay, a passive observer and the
 * provider-key variants kept outside the simulation.
 */
import {
  createFakeSystemOne,
  createFakeTextModel,
  type SystemOnePort,
  type TextModelPort,
} from "@ai-fantasy/ai";
import type { Session } from "@ai-fantasy/engine";

import type { ObserverConfig, ObserverMode, TrajectorySignature } from "./independence-model.ts";
import { signatureOfSession } from "./independence-signature.ts";

/** One call the trap adapter received before failing. */
export interface TrapCall {
  readonly role: "systemOne" | "textModel";
  readonly request: unknown;
}

/** The adapters that accuse any consultation of the AI ports. */
export interface TrapPorts {
  readonly systemOne: SystemOnePort;
  readonly textModel: TextModelPort;
  readonly calls: readonly TrapCall[];
}

/** A fake SOM and text model used as the alternating narrator. */
export interface FakeNarrator {
  readonly systemOne: ReturnType<typeof createFakeSystemOne>;
  readonly textModel: ReturnType<typeof createFakeTextModel>;
}

/** Fake narrators that alternate during replay; none of them should be called. */
export interface NarratorSwitch {
  readonly swap: () => FakeNarrator;
  readonly calls: () => number;
  readonly swaps: () => number;
}

/** What the passive reader saw. */
export interface ObserverReport {
  readonly mode: ObserverMode;
  readonly frequency: number;
  readonly queries: number;
  readonly failures: number;
  readonly last: TrajectorySignature | undefined;
}

/** A passive reader: it only queries the signature and never writes the state. */
export interface PassiveObserver {
  readonly at: (opportunity: number, session: Session, hashes: readonly string[]) => void;
  readonly report: () => ObserverReport;
}

/** The trap adapters, fake narrators and passive observer of one control run. */
export interface Harness {
  readonly ports: TrapPorts;
  readonly narrator: NarratorSwitch;
  readonly observer: PassiveObserver;
}

/** The adapters that fail if the simulation ever consults an AI port. */
export function createTrapPorts(): TrapPorts {
  const calls: TrapCall[] = [];
  const refuse = (role: TrapCall["role"], request: unknown): never => {
    calls.push({ role, request });
    throw new Error(
      "Erro: o adaptador de controle foi consultado — Solução: preserve o estado e remova a chamada de modelo.",
    );
  };
  const systemOne: SystemOnePort = {
    decide(call) {
      return refuse("systemOne", call);
    },
  };
  const textModel: TextModelPort = {
    renderLine(request) {
      return refuse("textModel", request);
    },
  };
  return { systemOne, textModel, calls };
}

function fakeNarrator(line: string): FakeNarrator {
  return {
    systemOne: createFakeSystemOne(),
    textModel: createFakeTextModel({ lines: [{ fala: line, gesto: "" }] }),
  };
}

/** Two deterministic fake narrators that alternate during a replay. */
export function createNarratorSwitch(): NarratorSwitch {
  const first = fakeNarrator("Primeira fala.");
  const second = fakeNarrator("Segunda fala.");
  let active = first;
  let swaps = 0;
  return {
    swap() {
      swaps += 1;
      active = active === first ? second : first;
      return active;
    },
    calls() {
      return [first, second].reduce(
        (total, narrator) =>
          total + narrator.systemOne.calls.length + narrator.textModel.requests.length,
        0,
      );
    },
    swaps: () => swaps,
  };
}

/** Queries the immutable signature at the configured opportunities, or fails. */
export function createPassiveObserver(config: ObserverConfig): PassiveObserver {
  let queries = 0;
  let failures = 0;
  let last: TrajectorySignature | undefined;
  const read = (session: Session, hashes: readonly string[]): void => {
    queries += 1;
    if (config.mode === "failing") {
      failures += 1;
      throw new Error(
        "Erro: o leitor passivo falhou — Solução: preserve o estado e repita a leitura.",
      );
    }
    last = signatureOfSession(session, hashes);
  };
  return {
    at(opportunity, session, hashes) {
      if (config.mode === "absent" || opportunity % config.frequency !== 0) {
        return;
      }
      read(session, hashes);
    },
    report: () => ({
      mode: config.mode,
      frequency: config.frequency,
      queries,
      failures,
      last,
    }),
  };
}

/** One trap adapter set, narrator switch and passive observer. */
export function createHarness(observer: ObserverConfig): Harness {
  return {
    ports: createTrapPorts(),
    narrator: createNarratorSwitch(),
    observer: createPassiveObserver(observer),
  };
}

export function withoutProviderKey<T>(run: () => T): T {
  return withProviderEnvironment(undefined, run);
}

export function withProviderKey<T>(key: string, run: () => T): T {
  return withProviderEnvironment(key, run);
}

function withProviderEnvironment<T>(key: string | undefined, run: () => T): T {
  const previous = process.env.OPENROUTER_API_KEY;
  if (key === undefined) {
    delete process.env.OPENROUTER_API_KEY;
  } else {
    process.env.OPENROUTER_API_KEY = key;
  }
  try {
    return run();
  } finally {
    if (previous === undefined) {
      delete process.env.OPENROUTER_API_KEY;
    } else {
      process.env.OPENROUTER_API_KEY = previous;
    }
  }
}
