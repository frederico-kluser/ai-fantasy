import { describe, expect, it } from "vitest";
import { classifyPilotFailure, failureReason } from "./pilot-interrupt.ts";

describe("VIL-03 interruption receipts", () => {
  it("given an exhausted quota or frame when a publication stops then account for disk censoring", () => {
    expect(
      classifyPilotFailure(new Error("Erro: PILOT_STORAGE_DISK_LIMIT — Solução: preservar.")),
    ).toBe("censored-disk");
    expect(
      classifyPilotFailure(new Error("Erro: PILOT_STORAGE_FRAME_LIMIT — Solução: preservar.")),
    ).toBe("censored-disk");
    expect(classifyPilotFailure({ code: "ENOSPC" })).toBe("censored-disk");
    expect(classifyPilotFailure({ code: "EDQUOT" })).toBe("censored-disk");
  });
  it("given an interrupted reader when the browser or child exits then retain an environment failure", () => {
    expect(
      classifyPilotFailure(
        new Error("page.evaluate: Target page, context or browser has been closed"),
      ),
    ).toBe("failed-environment");
    expect(classifyPilotFailure({ signal: "SIGKILL" })).toBe("failed-environment");
    expect(classifyPilotFailure({ code: "EIO" })).toBe("failed-environment");
  });
  it("given a verified corruption when classifying then never turn the contract violation into censoring", () => {
    expect(
      classifyPilotFailure(new Error("Erro: PILOT_STORAGE_DIGEST — Solução: preservar.")),
    ).toBe("failed-contract");
    expect(classifyPilotFailure(new Error("REFERENCE"))).toBe("failed-contract");
    expect(classifyPilotFailure(new Error("censored-made-up"))).toBe("failed-contract");
  });
  it("given a technical stop between cuts when classifying then retain the exact reason", () => {
    expect(classifyPilotFailure(new Error("censored-deadline"))).toBe("censored-deadline");
    expect(classifyPilotFailure(new Error("censored-memory"))).toBe("censored-memory");
    expect(classifyPilotFailure(new Error("censored-operations"))).toBe("censored-operations");
    expect(classifyPilotFailure({ code: "ENOMEM" })).toBe("censored-memory");
  });
});

it("given a reader error when writing the receipt then keep a bounded reason without private paths", () => {
  const command = new Error("Command failed in /private/example/name");
  expect(failureReason(command)).toBe("UNKNOWN");
  expect(failureReason({ code: "ENOSPC", message: "/private/example/name" })).toBe("ENOSPC");
  expect(failureReason(new Error("Erro: PILOT_STORAGE_DIGEST — Solução: conferir."))).toBe(
    "PILOT_STORAGE_DIGEST",
  );
  expect(failureReason(new Error("REFERENCE"))).toBe("REFERENCE");
});
