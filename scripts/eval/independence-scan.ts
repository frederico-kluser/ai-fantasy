/**
 * Static boundary of the simulation core (BASE-05): maps every import of the
 * simulation sources and refuses AI ports, narration, presentation and cache.
 */
import { readdirSync, readFileSync } from "node:fs";
import { builtinModules } from "node:module";
import { join, posix } from "node:path";

import { INPUT_KINDS } from "@ai-fantasy/engine";
import ts from "typescript";

/** A source file with its repository-relative POSIX path. */
export interface SourceFile {
  readonly path: string;
  readonly source: string;
}

/** One dependency of the simulation core that the boundary forbids. */
export interface BoundaryViolation {
  readonly file: string;
  readonly specifier: string;
  readonly reason: string;
}

/** What each campaign or session input means for the simulation. */
export interface CampaignInputMap {
  readonly header: {
    readonly causal: readonly string[];
    readonly presentation: readonly string[];
    readonly refused: readonly string[];
  };
  readonly entries: {
    readonly causal: readonly string[];
    readonly record: readonly string[];
    readonly presentation: readonly string[];
    readonly refused: readonly string[];
  };
  readonly inputs: readonly string[];
}

const ENGINE_ROOT = "packages/engine/";
const SOURCE_FILE = /\.[cm]?[jt]sx?$/;
const TEST_FILE = /\.(test|spec)\.[cm]?[jt]sx?$/;
const BUILTINS = new Set(builtinModules);
const AI_PORTS = /^@ai-fantasy\/ai(?:\/|$)|(^|\/)openrouter(\/|$)/;
const APPS = /^@ai-fantasy\/(?:server|web)(?:\/|$)|^(?:react|react-dom|fastify)(?:\/|$)/;
const WORKSPACE = /^@ai-fantasy\//;
const PRESENTATION =
  /(?:^|\/)[^/]*(?:narration|narrator|presentation|cache|prose|caption|legenda|reading)[^/]*(?:\/|$)/i;
const REFUSED = ["cache", "prose", "narration", "caption", "legenda"] as const;

function isBuiltin(specifier: string): boolean {
  return specifier.startsWith("node:") || BUILTINS.has(specifier);
}

/** Every module specifier of a file: static, type-only, dynamic, re-export and `require`. */
export function importsOf(source: string): string[] {
  return ts.preProcessFile(source, true, true).importedFiles.map((entry) => entry.fileName);
}

function relativeReason(path: string, specifier: string): string | undefined {
  const target = posix.normalize(posix.join(posix.dirname(path), specifier));
  if (!target.startsWith(ENGINE_ROOT)) {
    return "the simulation core may not reach outside packages/engine";
  }
  return PRESENTATION.test(target)
    ? "the simulation core may not import narration, presentation or cache"
    : undefined;
}

function packageReason(specifier: string): string | undefined {
  if (AI_PORTS.test(specifier)) {
    return "the simulation core may not import the AI ports or adapters";
  }
  if (APPS.test(specifier)) {
    return "the simulation core may not import application or UI packages";
  }
  if (WORKSPACE.test(specifier)) {
    return "the simulation core may not import another workspace package";
  }
  return PRESENTATION.test(specifier)
    ? "the simulation core may not import narration, presentation or cache"
    : undefined;
}

/** Why `specifier` is forbidden for the simulation core, if it is. */
export function forbiddenReason(path: string, specifier: string): string | undefined {
  if (isBuiltin(specifier)) {
    return "the simulation core may not import Node.js built-ins";
  }
  if (specifier.startsWith(".") || specifier.startsWith("/")) {
    return relativeReason(path, specifier);
  }
  return packageReason(specifier);
}

/** Finds every import that breaks the simulation-independence boundary. */
export function findForbiddenDependencies(files: readonly SourceFile[]): BoundaryViolation[] {
  return files
    .filter(({ path }) => !TEST_FILE.test(path))
    .flatMap((entry) =>
      importsOf(entry.source).flatMap((specifier) => {
        const reason = forbiddenReason(entry.path, specifier);
        return reason === undefined ? [] : [{ file: entry.path, specifier, reason }];
      }),
    );
}

/** Reads the production sources of the simulation core (`packages/engine/src`). */
export function readSimulationSources(root: string): SourceFile[] {
  const sourceDir = join(root, "packages", "engine", "src");
  return readdirSync(sourceDir, { recursive: true, encoding: "utf8" })
    .map((relative) => `packages/engine/src/${relative.replaceAll("\\", "/")}`)
    .filter((path) => SOURCE_FILE.test(path) && !TEST_FILE.test(path))
    .map((path) => ({ path, source: readFileSync(join(root, path), "utf8") }));
}

/**
 * The input map of the historical session format: only `step` with a typed
 * engine input is causal. Draws and events are records; `ai` calls and the
 * header `presentation` are passive; narrative or cache entries are refused.
 */
export function campaignInputMap(): CampaignInputMap {
  return {
    header: { causal: ["setup"], presentation: ["presentation"], refused: [...REFUSED] },
    entries: {
      causal: ["step"],
      record: ["draw", "event"],
      presentation: ["ai"],
      refused: [...REFUSED],
    },
    inputs: [...INPUT_KINDS],
  };
}
