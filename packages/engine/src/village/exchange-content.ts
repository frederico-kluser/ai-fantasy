/** Convert an existing act without reading dialogue text, scores, or plans of other residents. */
import type { ActLabel } from "../acts/label.ts";
import type { ActId } from "../presets/acts.ts";
import { encounterResidentOf } from "./encounter-projection.ts";
import type { EncounterDecided, EncounterProjection } from "./encounter-types.ts";
import type {
  ExchangeContent,
  Intent,
  Supplement,
  Terms,
  VillageExchangeContext,
} from "./exchange-schema.ts";

const kinds: Partial<Record<ActId, ExchangeContent["kind"]>> = {
  REQUEST: "REQUEST",
  OFFER: "OFFER",
  TELL: "REPORT",
  ACCEPT: "ACCEPTANCE",
  REFUSE: "REFUSAL",
  STAY_SILENT: "SILENCE",
};

function meaning(label: ActLabel | null): ExchangeContent["kind"] {
  if (!label) return "SILENCE";
  if (label.act === "OFFER" && label.object === "PROMISE") return "PROMISE";
  return kinds[label.act] ?? "ACT";
}

function supports(label: ActLabel | null, terms: Terms | undefined) {
  if (!label) return !terms;
  if (label.act === "TELL") return true;
  if (label.act !== "OFFER" && label.act !== "REQUEST") return !terms;
  if (label.object === "MONEY") return terms !== undefined && terms.kind !== "ITEM";
  if (label.object === "ITEM") return terms?.kind === "ITEM";
  if (label.object === "PROMISE") return true;
  return !terms;
}

function targetOf(projection: EncounterProjection, label: ActLabel | null) {
  if (!label) return [];
  if (label.targets === "GROUP") return "GROUP" as const;
  const targets = [];
  for (const id of label.targets) {
    const resident = encounterResidentOf(projection, id);
    if (resident === null) return null;
    targets.push(resident);
  }
  return targets;
}

function contentOf(
  projection: EncounterProjection,
  label: ActLabel | null,
  terms: Terms | undefined,
): ExchangeContent {
  const subject =
    label?.topic.type === "PERSON" ? encounterResidentOf(projection, label.topic.person) : null;
  return {
    kind: meaning(label),
    act: label?.act ?? null,
    object: label?.object ?? null,
    topic: label?.topic.type ?? null,
    subject,
    terms: terms ?? null,
  };
}
/** A signature is a visible gesture attached to a proposal or acceptance, never a transfer. */
export function spoken(
  projection: EncounterProjection,
  command: EncounterDecided,
  input: Supplement,
) {
  const { label } = command;
  if (!supports(label, input.terms)) return null;
  const targets = targetOf(projection, label);
  if (!targets) return null;
  const value = contentOf(projection, label, input.terms);
  if (input.signed && !["REQUEST", "OFFER", "PROMISE", "ACCEPTANCE"].includes(value.kind))
    return null;
  return { value, targets };
}

function ownGoal(ctx: VillageExchangeContext, cmd: EncounterDecided, id: number) {
  const { goals } = ctx;
  if (!goals || goals.resident !== cmd.resident || goals.at !== cmd.at) return false;
  return goals.projects.some(
    (project) =>
      project.id === id && (project.status === "ACTIVE" || project.status === "DEFERRED"),
  );
}

function ownQuery(ctx: VillageExchangeContext, cmd: EncounterDecided, id: number) {
  const { inference } = ctx;
  if (!inference || inference.resident !== cmd.resident || inference.at !== cmd.at) return false;
  return inference.queries.some((row) => row.id === id);
}

function ownCharge(ctx: VillageExchangeContext, cmd: EncounterDecided, id: number) {
  if (cmd.label?.act !== "STAY_SILENT") return false;
  return ctx.decision.encounter.applied.some(
    (row) =>
      row.kind === "CHARGE" &&
      row.eventId === id &&
      row.resident === cmd.resident &&
      row.instant <= cmd.at,
  );
}

/** A personal reason is declared with its alternative, not guessed from the outcome. */
export function ownIntent(ctx: VillageExchangeContext, cmd: EncounterDecided, input: Supplement) {
  if (!input.intention) return !input.omission;
  const { alternative, project, query, charge } = input.intention;
  if (!cmd.label || alternative === cmd.label.act) return false;
  if (project !== undefined && !ownGoal(ctx, cmd, project)) return false;
  if (query !== undefined && !ownQuery(ctx, cmd, query)) return false;
  return charge === undefined || ownCharge(ctx, cmd, charge);
}

/** Normalize optional keys so a parsed request cannot put undefined in a replay. */
export function intention(value: Intent | undefined): Intent | null {
  if (!value) return null;
  const { motive, alternative, project, query, charge } = value;
  return {
    motive,
    alternative,
    ...(project === undefined ? {} : { project }),
    ...(query === undefined ? {} : { query }),
    ...(charge === undefined ? {} : { charge }),
  };
}
