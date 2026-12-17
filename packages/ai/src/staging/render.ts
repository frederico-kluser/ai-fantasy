/** Tries to stage an act within the observed conversation budget (ai-integration §5). */
import { fallbackLine } from "../fallback.ts";
import { validateLine, type LineError, type RenderedLine } from "../line.ts";
import type { TextModelPort } from "../ports.ts";
import { TEXT_RETRY_INSTRUCTION, TEXT_SYSTEM_PROMPT } from "../prompts/text.ts";
import type { ModelCallRecord } from "../record.ts";
import type { StagingPackage, TextRenderRequest, TextRenderResult } from "./schema.ts";

/** Opens a text port whose records are kept by the caller. */
export type TextModelSource = (
  record: (entry: ModelCallRecord) => void,
) => TextModelPort | undefined;

/** The dollar ceiling and the charges already observed for this conversation. */
export interface TextBudget {
  readonly spentUsd: number;
  readonly ceilingUsd: number | undefined;
}

interface Trace {
  readonly attempts: ModelCallRecord[];
  readonly validation: (LineError | null)[];
}

/** The new charge, preserving failed attempts that reported usage. */
export function textCharge(attempts: readonly ModelCallRecord[]): number {
  return attempts.reduce((total, record) => total + (record.costUsd ?? 0), 0);
}

/** Whether another paid attempt would take place after reaching the ceiling. */
export function textBudgetReached(budget: TextBudget, costUsd = 0): boolean {
  return budget.ceilingUsd !== undefined && budget.spentUsd + costUsd >= budget.ceilingUsd;
}

const PAST_EPISODE =
  /\b(?:ontem|anteontem|de novo|da outra vez|depois daquilo|na última vez|na semana passada)\b/iu;

/** Marks a reference to a prior episode while the speaker has no recorded facts in its package. */
export function possibleInventedFact(line: RenderedLine, staging: StagingPackage): boolean {
  return (
    staging.knownFacts.length === 0 &&
    [line.fala, line.gesto].some((text) => PAST_EPISODE.test(text))
  );
}

/** The ready line of the resolved act when no model line can be displayed. */
export function readyText(
  request: TextRenderRequest,
  reason: string,
  budgetExceeded = false,
): TextRenderResult {
  const { act, tone, target } = request.fallback;
  return {
    fact: request.fact,
    outcome: "FALLBACK",
    reason,
    line: fallbackLine(act, tone, request.fact, target ?? undefined),
    cached: false,
    budgetExceeded,
    possibleInventedFact: false,
    attempts: [],
    validation: [],
    costUsd: 0,
  };
}

type AttemptOutcome =
  | { readonly kind: "VALID"; readonly line: RenderedLine }
  | { readonly kind: "FAILED"; readonly reason: string; readonly retry: boolean };

async function tryLine(
  model: TextModelPort,
  request: TextRenderRequest,
  trace: Trace,
  reinforce: boolean,
): Promise<AttemptOutcome> {
  const system = reinforce ? `${TEXT_SYSTEM_PROMPT} ${TEXT_RETRY_INSTRUCTION}` : TEXT_SYSTEM_PROMPT;
  const response = await model.renderLine({ system, package: request.package });
  if (!response.ok) {
    trace.validation.push(null);
    return {
      kind: "FAILED",
      reason: response.error.kind,
      retry: response.error.kind === "INVALID_RESPONSE",
    };
  }
  const validated = validateLine(response.value.line, request.knownNames);
  trace.validation.push(validated.ok ? null : validated.error);
  return validated.ok
    ? { kind: "VALID", line: validated.value }
    : { kind: "FAILED", reason: validated.error.code, retry: true };
}

function withTrace(result: TextRenderResult, trace: Trace): TextRenderResult {
  return { ...result, ...trace, costUsd: textCharge(trace.attempts) };
}

/** Stages one act, retrying validation once and checking the ceiling before both calls. */
export async function renderText(
  request: TextRenderRequest,
  source: TextModelSource,
  budget: TextBudget,
): Promise<TextRenderResult> {
  const trace: Trace = { attempts: [], validation: [] };
  if (textBudgetReached(budget)) {
    return readyText(request, "BUDGET_EXCEEDED", true);
  }
  const model = source((entry) => trace.attempts.push(entry));
  if (model === undefined) {
    return readyText(request, "MISSING_KEY");
  }
  let result = await tryLine(model, request, trace, false);
  if (result.kind === "FAILED" && result.retry) {
    if (textBudgetReached(budget, textCharge(trace.attempts))) {
      return withTrace(readyText(request, "BUDGET_EXCEEDED", true), trace);
    }
    result = await tryLine(model, request, trace, true);
  }
  const budgetExceeded = textBudgetReached(budget, textCharge(trace.attempts));
  if (result.kind === "FAILED") {
    return withTrace(readyText(request, result.reason, budgetExceeded), trace);
  }
  return {
    fact: request.fact,
    line: result.line,
    outcome: "MODEL",
    reason: null,
    cached: false,
    budgetExceeded,
    possibleInventedFact: possibleInventedFact(result.line, request.package),
    ...trace,
    costUsd: textCharge(trace.attempts),
  };
}
