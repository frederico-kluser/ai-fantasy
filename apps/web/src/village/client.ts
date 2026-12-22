/** One outstanding operation. The next batch is requested only after its predecessor commits. */
import { nextCut } from "./clock.ts";
import {
  replySchema,
  type VillageCommand,
  type VillageIssue,
  type VillageView,
} from "./protocol.ts";

export interface VillagePort {
  postMessage(message: unknown): void;
  onmessage: ((event: { readonly data: unknown }) => void) | null;
  onerror: (() => void) | null;
  readonly terminate: () => void;
}

export type VillagePhase =
  | "IDLE"
  | "CREATING"
  | "OPENING"
  | "RUNNING"
  | "PAUSING"
  | "CANCELLING"
  | "PAUSED"
  | "CANCELLED"
  | "READY"
  | "FAILED";

export interface VillageStatus {
  readonly phase: VillagePhase;
  readonly view: VillageView | null;
  readonly error: VillageIssue | null;
  readonly campaign: number | null;
}

export const initialStatus: VillageStatus = {
  phase: "IDLE",
  view: null,
  error: null,
  campaign: null,
};

const pendingPhase: Record<VillageCommand["kind"], VillagePhase> = {
  CREATE: "CREATING",
  OPEN: "OPENING",
  ADVANCE: "RUNNING",
  RESUME: "RUNNING",
};

function completed(phase: VillagePhase, view: VillageView): VillagePhase {
  if (phase === "CANCELLING") return "CANCELLED";
  if (view.at === view.target) return "READY";
  if (phase === "PAUSING" || phase === "OPENING") return "PAUSED";
  return "RUNNING";
}

function expected(command: VillageCommand, prior: VillageView | null, view: VillageView) {
  if (command.campaign !== view.campaign) return false;
  if (command.kind === "OPEN") return true;
  if (command.kind === "CREATE") return view.revision === 1 && view.at === 0;
  if (!prior || view.block !== prior.block || view.revision !== command.revision + 1) return false;
  const cut = nextCut(prior.calendar, prior, command.kind === "ADVANCE" ? command.date : null);
  return matchesCut(cut, view);
}

function matchesCut(cut: ReturnType<typeof nextCut>, view: VillageView) {
  return cut !== null && view.at === cut.at && view.target === cut.target && view.from === cut.from;
}

class VillageClient {
  private readonly port: VillagePort;
  private readonly publish: (state: VillageStatus) => void;
  private active = initialStatus;
  private pending: VillageCommand | null = null;
  private id = 0;

  constructor(port: VillagePort, publish: (state: VillageStatus) => void) {
    this.port = port;
    this.publish = publish;
    port.onmessage = ({ data }) => {
      this.receive(data);
    };
    port.onerror = () => {
      this.fail("WORKER");
    };
  }

  state() {
    return this.active;
  }

  private update(next: VillageStatus) {
    this.active = next;
    this.publish(next);
  }

  private fail(error: VillageIssue) {
    this.pending = null;
    this.update({ ...this.active, phase: "FAILED", error });
  }

  send(command: VillageCommand) {
    if (this.pending) return;
    this.pending = command;
    this.id += 1;
    this.update({
      phase: pendingPhase[command.kind],
      view: this.active.view,
      error: null,
      campaign: command.campaign,
    });
    try {
      this.port.postMessage({ v: 1, id: this.id, command });
    } catch {
      this.fail("WORKER");
    }
  }

  private receive(raw: unknown) {
    const command = this.pending;
    if (!command) return;
    const parsed = replySchema.safeParse(raw);
    if (!parsed.success) {
      this.fail("PROTOCOL");
      return;
    }
    const reply = parsed.data;
    if (reply.id > 0 && reply.id < this.id) return;
    if (reply.id !== this.id) {
      this.fail("PROTOCOL");
      return;
    }
    if (!reply.ok) {
      this.fail(reply.error);
      return;
    }
    const { view } = reply;
    if (!expected(command, this.active.view, view)) {
      this.fail("PROTOCOL");
      return;
    }
    this.pending = null;
    const phase = completed(this.active.phase, view);
    this.update({ phase, view, error: null, campaign: view.campaign });
    if (phase === "RUNNING")
      this.send({ kind: "RESUME", campaign: view.campaign, revision: view.revision });
  }

  stop(intent: "PAUSE" | "CANCEL") {
    if (this.active.phase !== "RUNNING") return;
    this.update({ ...this.active, phase: intent === "PAUSE" ? "PAUSING" : "CANCELLING" });
  }

  close() {
    this.port.onmessage = null;
    this.port.onerror = null;
    this.port.terminate();
    this.pending = null;
  }
}

/** Bind the serial client to either the dedicated worker or a controlled test port. */
export function createVillageClient(port: VillagePort, publish: (state: VillageStatus) => void) {
  return new VillageClient(port, publish);
}

/** Spawn lazily so a conversation does not load the separate calendar executor. */
export function browserPort(): VillagePort {
  const worker = new Worker(new URL("./village.worker.ts", import.meta.url), {
    type: "module",
    name: "village",
  });
  const port: VillagePort = {
    postMessage: (message) => {
      worker.postMessage(message);
    },
    onmessage: null,
    onerror: null,
    terminate: () => {
      worker.terminate();
    },
  };
  worker.addEventListener("message", (event: MessageEvent<unknown>) =>
    port.onmessage?.({ data: event.data }),
  );
  worker.addEventListener("error", () => port.onerror?.());
  worker.addEventListener("messageerror", () => port.onerror?.());
  return port;
}
