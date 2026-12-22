/** Local campaign recovery CLI. A report never exposes campaign names, text, credentials or paths. */
import { err, ok } from "@ai-fantasy/engine";
import { inspectSource, makeManifest } from "./recovery/media.ts";
import {
  messages,
  requestSchema,
  signature,
  type Answer,
  type Proof,
  type Request,
  type Source,
} from "./recovery/model.ts";
import { plan, transfer, type Controls } from "./recovery/transfer.ts";

export interface RecoveryReport {
  readonly version: 0 | 1 | 2;
  readonly confirmation: string | null;
  readonly proof: Proof;
  readonly history: string;
  readonly inventory: string;
  readonly files: number;
  readonly bytes: number;
  readonly requiredBytes: number | null;
  readonly availableBytes: number | null;
}

function admissible(input: Request, source: Source): Answer<true> {
  if (input.operation === "inspect") return ok(true);
  if (input.operation === "backup") return source.version === 0 ? ok(true) : err("MANIFEST");
  if (!source.version) return err("MANIFEST");
  if (input.expected && input.expected !== source.confirmation) return err("CONFIRMATION");
  if (input.operation === "migrate" && source.version !== 1) return err("MANIFEST");
  return ok(true);
}

function summary(source: Source): RecoveryReport {
  return {
    version: source.version,
    confirmation: source.confirmation,
    proof: source.proof,
    history: signature(source.proof),
    inventory: signature(source.files),
    files: source.files.length,
    bytes: source.files.reduce((total, file) => total + file.bytes, 0),
    requiredBytes: null,
    availableBytes: null,
  };
}

function execute(input: Request, controls: Controls): Answer<RecoveryReport> {
  const opened = inspectSource(input.source);
  if (!opened.ok) return opened;
  const source = opened.value;
  const valid = admissible(input, source);
  if (!valid.ok) return valid;
  const report = summary(source);
  if (!input.destination) return ok(report);
  const manifest = input.operation === "restore" ? null : makeManifest(source);
  const target = plan(source, input.destination, manifest, controls);
  if (!target.ok) return target;
  const { requiredBytes, availableBytes } = target.value;
  const planned = { ...report, requiredBytes, availableBytes };
  if (input.operation === "inspect") return ok(planned);
  const installed = transfer(source, target.value, manifest, controls);
  if (!installed.ok) return installed;
  return ok({
    ...planned,
    version: manifest ? 2 : 0,
    confirmation: manifest ? manifest.confirmation : source.confirmation,
  });
}

/** Inspect, back up, migrate a verified medium, or restore to a fresh data root. */
export function runRecovery(raw: unknown, controls: Controls = {}): Answer<RecoveryReport> {
  const request = requestSchema.safeParse(raw);
  if (!request.success) return err("USAGE");
  try {
    return execute(request.data, controls);
  } catch (error) {
    const code = error instanceof Error && "code" in error ? error.code : null;
    if (code === "ENOSPC" || code === "EDQUOT") return err("NO_SPACE");
    if (code === "ENOENT" || code === "ENOTDIR") return err("INCOMPLETE");
    return err("IO");
  }
}

/** Parse only explicit local arguments. Extra or missing options never initiate a copy. */
export function recoveryCli(args: readonly string[]) {
  const [operation, source, destination, expected] = args;
  if (args.length > 4) return err("USAGE" as const);
  return runRecovery({
    operation,
    source,
    destination,
    ...(expected === undefined ? {} : { expected }),
  });
}

if (import.meta.main) {
  const result = recoveryCli(process.argv.slice(2));
  if (result.ok) {
    const { proof, ...report } = result.value;
    console.log(
      JSON.stringify({
        ...report,
        versions: proof.versions,
        scenes: proof.scenes.length,
        villages: proof.villages.length,
      }),
    );
  } else {
    console.error(messages[result.error]);
    process.exitCode = result.error === "USAGE" ? 2 : 1;
  }
}
