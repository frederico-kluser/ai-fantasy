/** Local recovery formats. A media version never substitutes for a simulation version. */
import { createHash } from "node:crypto";
import { readFileSync, readdirSync } from "node:fs";
import { join, sep } from "node:path";
import { fileURLToPath } from "node:url";
import {
  canonicalize,
  DRAW_ADDRESS_VERSION,
  ENGINE_VERSION,
  PRESETS_VERSION,
  SESSION_FORMAT_VERSION,
  VILLAGE_STORAGE_FORMAT_VERSION,
  type Result,
} from "@ai-fantasy/engine";
import { z } from "zod";

export const limit = 32 * 1024 * 1024;
export const checksum = z.string().regex(/^[0-9a-f]{64}$/);
const stateHash = z.string().regex(/^[0-9a-f]{16}$/);
const count = z.int().nonnegative();

export const messages = {
  USAGE:
    "Erro: comando inválido — Solução: use inspect, backup, migrate ou restore e os diretórios locais.",
  UNSAFE_PATH:
    "Erro: caminho de campanha inseguro — Solução: use diretórios locais sem links ou nomes inválidos.",
  INCOMPLETE:
    "Erro: faltam arquivos confirmados — Solução: preserve a origem e confira outra cópia integral.",
  LIMIT:
    "Erro: tamanho acima do limite — Solução: mantenha o original e use o leitor adequado ao volume.",
  HISTORY:
    "Erro: histórico inconsistente — Solução: reabra uma cópia íntegra com as mesmas regras.",
  READER_REQUIRED:
    "Erro: falta o leitor, a versão ou o perfil compatível — Solução: preserve os arquivos e recupere o ambiente original.",
  MANIFEST:
    "Erro: manifesto de mídia inválido — Solução: inspecione uma cópia completa sem editar o manifesto.",
  CONFIRMATION:
    "Erro: a confirmação não corresponde à mídia — Solução: confira a assinatura guardada separadamente.",
  DESTINATION:
    "Erro: destino indisponível — Solução: indique uma pasta nova fora da origem, com diretório pai existente.",
  NO_SPACE:
    "Erro: espaço insuficiente — Solução: escolha outro destino com espaço livre para a cópia completa.",
  CHANGED:
    "Erro: a origem mudou durante a cópia — Solução: pare os escritores e reinicie com um destino novo.",
  INTERRUPTED:
    "Erro: operação interrompida antes da publicação — Solução: confira a origem e reinicie a cópia.",
  IO: "Erro: falha de leitura ou escrita local — Solução: verifique o volume e as permissões e use uma cópia íntegra.",
} as const;

export type Issue = keyof typeof messages;
export type Answer<T> = Result<T, Issue>;

const base = { source: z.string().min(1), destination: z.string().min(1) };
export const requestSchema = z.discriminatedUnion("operation", [
  z.strictObject({
    ...base,
    operation: z.literal("inspect"),
    destination: base.destination.optional(),
  }),
  z.strictObject({ ...base, operation: z.literal("backup") }),
  z.strictObject({ ...base, operation: z.literal("migrate"), expected: checksum.optional() }),
  z.strictObject({ ...base, operation: z.literal("restore"), expected: checksum.optional() }),
]);
export type Request = z.output<typeof requestSchema>;

export const fileEntry = z.strictObject({
  path: z.string().regex(/^[a-z0-9][a-z0-9.-]*(?:\/[a-z0-9][a-z0-9.-]*)+$/),
  bytes: count,
  digest: checksum,
});
export type FileEntry = z.infer<typeof fileEntry>;

const versions = z.strictObject({
  engine: z.string(),
  presets: z.string(),
  rules: checksum,
  catalogs: checksum,
  session: count,
  storage: count,
  draws: count,
  profile: z.literal("FOUNDING_LIFE"),
  profileHash: checksum,
});
const sceneProof = z.strictObject({
  campaign: z.string(),
  slice: z.string(),
  steps: count,
  world: stateHash,
  state: stateHash,
  nextDraw: stateHash,
  nextStep: stateHash.nullable(),
});
const villageProof = z.strictObject({
  campaign: count,
  branch: count,
  revision: count,
  at: count,
  root: stateHash,
  manifest: stateHash,
  ancestor: count.nullable(),
  cut: count.nullable(),
  origin: stateHash.nullable(),
  calendar: stateHash,
  foundation: stateHash,
  state: stateHash,
  nextDraw: stateHash,
  sharedDraw: stateHash,
});
export const proofSchema = z.strictObject({
  versions,
  scenes: z.array(sceneProof),
  villages: z.array(villageProof),
});
export type SceneProof = z.infer<typeof sceneProof>;
export type VillageProof = z.infer<typeof villageProof>;
export type Proof = z.infer<typeof proofSchema>;

/** An ordered file digest or a digest over a canonical, integer-safe recovery document. */
export function digest(data: Buffer | string) {
  return createHash("sha256").update(data).digest("hex");
}

export function signature(value: unknown) {
  return digest(canonicalize(value));
}

function tree(root: string, selected: (path: string) => boolean) {
  const files = readdirSync(root, { recursive: true, encoding: "utf8" })
    .map((path) => path.split(sep).join("/"))
    .filter(selected)
    .sort();
  return signature(files.map((path) => ({ path, digest: digest(readFileSync(join(root, path))) })));
}

let references: Proof["versions"] | undefined;

/** Pin the installed rule sources, preset catalogs and calendar profile once per local process. */
export function dependencies(): Proof["versions"] {
  if (references) return references;
  const engine = fileURLToPath(new URL("../../packages/engine/src/", import.meta.url));
  const web = fileURLToPath(new URL("../../apps/web/src/village/", import.meta.url));
  references = {
    engine: ENGINE_VERSION,
    presets: PRESETS_VERSION,
    session: SESSION_FORMAT_VERSION,
    storage: VILLAGE_STORAGE_FORMAT_VERSION,
    draws: DRAW_ADDRESS_VERSION,
    profile: "FOUNDING_LIFE",
    rules: tree(engine, (path) => path.endsWith(".ts") && !path.endsWith(".test.ts")),
    catalogs: tree(
      join(engine, "presets"),
      (path) => !path.endsWith(".test.ts") && path.includes("."),
    ),
    profileHash: tree(web, (path) => ["calendar.ts", "protocol.ts", "clock.ts"].includes(path)),
  };
  return references;
}

export interface Inventory {
  readonly files: readonly FileEntry[];
  readonly proof: Proof;
}

export interface Source extends Inventory {
  readonly root: string;
  readonly data: string;
  readonly version: 0 | 1 | 2;
  readonly confirmation: string | null;
}
