/**
 * Contract of BASE-03 for the village measurement protocol: the machine-readable
 * budget sheet, the frozen reserve plan and the reconciled attempt report.
 *
 * The protocol is specified in `docs/engineering/village-performance.md`. Reports
 * keep every planned attempt, including censored and failed ones; the checkers
 * refuse missing attempts, over-deadline completions and budgets claimed over
 * successes only.
 */
import { z } from "zod";

/** Version of the measurement protocol and of the report schemas. */
export const VILLAGE_PERFORMANCE_PROTOCOL = "village-performance-v1";

const isoDate = z.iso.date();

/** Budget rows that must exist as distinct metrics with owner and unit. */
export const REQUIRED_BUDGET_ROWS = [
  "engine-mean",
  "engine-p95",
  "memory-peak",
  "bytes-year",
  "restore-latest",
  "restore-old",
  "diagnostic",
  "persistence",
  "presentation",
] as const;

const budgetProfileSchema = z.strictObject({
  id: z.string().min(1),
  role: z.string().min(1),
  hardware: z.string().min(1),
});

const frozenBudgetSchema = z.strictObject({
  limit: z.string().min(1),
  freezeDate: isoDate,
  reviewDate: isoDate,
  evidence: z.string().min(1),
});

const budgetRowSchema = z.strictObject({
  id: z.string().min(1),
  dimension: z.string().min(1),
  unit: z.string().min(1),
  owner: z.string().min(1),
  reviewer: z.string().min(1),
  hypothesis: z.string().min(1),
  source: z.string().min(1),
  frozen: frozenBudgetSchema.nullable(),
});

/** Budget sheet (`eval/village/performance/budget-sheet.json`) of BASE-03. */
export const budgetSheetSchema = z
  .strictObject({
    protocol: z.literal(VILLAGE_PERFORMANCE_PROTOCOL),
    date: isoDate,
    profiles: z.array(budgetProfileSchema).min(1),
    rows: z.array(budgetRowSchema).min(1),
  })
  .superRefine((sheet, context) => {
    const ids = sheet.rows.map((row) => row.id);
    if (new Set(ids).size !== ids.length) {
      context.addIssue({ code: "custom", path: ["rows"], message: "ids de orçamento repetidos" });
    }
    for (const required of REQUIRED_BUDGET_ROWS) {
      if (!ids.includes(required)) {
        context.addIssue({
          code: "custom",
          path: ["rows"],
          message: `linha obrigatória ausente: ${required}`,
        });
      }
    }
  });

/** Parsed budget sheet. */
export type BudgetSheet = z.output<typeof budgetSheetSchema>;

/** Validates the budget sheet and its required dimensions. */
export function parseBudgetSheet(input: unknown): BudgetSheet {
  return budgetSheetSchema.parse(input);
}

const plannedAttemptSchema = z.strictObject({
  id: z.string().min(1),
  unit: z.string().min(1),
});

/** Frozen reserve plan: the planned attempts and the dates that precede access. */
export const reservePlanSchema = z
  .strictObject({
    protocol: z.literal(VILLAGE_PERFORMANCE_PROTOCOL),
    reserveId: z.string().min(1),
    planHash: z.string().min(16),
    scope: z.string().min(1),
    independentUnit: z.string().min(1),
    freezeDate: isoDate,
    reviewDate: isoDate,
    openedAt: isoDate,
    planned: z.array(plannedAttemptSchema).min(1),
  })
  .superRefine((plan, context) => {
    if (plan.freezeDate > plan.reviewDate) {
      context.addIssue({
        code: "custom",
        path: ["reviewDate"],
        message: "congelamento depois da revisão",
      });
    }
    if (plan.freezeDate >= plan.openedAt || plan.reviewDate >= plan.openedAt) {
      context.addIssue({
        code: "custom",
        path: ["openedAt"],
        message: "revisão ou congelamento não precede a abertura da reserva",
      });
    }
    const ids = plan.planned.map((attempt) => attempt.id);
    if (new Set(ids).size !== ids.length) {
      context.addIssue({
        code: "custom",
        path: ["planned"],
        message: "tentativa planejada repetida",
      });
    }
  });

/** Parsed reserve plan. */
export type ReservePlan = z.output<typeof reservePlanSchema>;

/** Terminal outcome of one planned attempt. */
export const attemptOutcomeSchema = z.enum([
  "completed",
  "censored-operator",
  "censored-deadline",
  "censored-memory",
  "censored-disk",
  "censored-operations",
  "failed-contract",
  "failed-environment",
  "failed-version",
]);

/** Terminal outcome of an attempt. */
export type AttemptOutcome = z.output<typeof attemptOutcomeSchema>;

const attemptSchema = z.strictObject({
  id: z.string().min(1),
  unit: z.string().min(1),
  outcome: attemptOutcomeSchema,
  elapsedMs: z.number().nonnegative(),
  deadlineMs: z.number().positive(),
});

const notStartedSchema = z.strictObject({
  id: z.string().min(1),
  unit: z.string().min(1),
  reason: z.string().min(1),
});

/** Report of every planned attempt against its frozen reserve plan. */
export const villageReportSchema = z.strictObject({
  protocol: z.literal(VILLAGE_PERFORMANCE_PROTOCOL),
  reserveId: z.string().min(1),
  planHash: z.string().min(16),
  attempts: z.array(attemptSchema),
  notStarted: z.array(notStartedSchema),
  claims: z.strictObject({ limitMet: z.boolean() }),
});

/** Parsed attempt report. */
export type VillageReport = z.output<typeof villageReportSchema>;

/** Reconciled counts, completion rates, censoring and conditional p95. */
export interface VillageReconciliation {
  readonly planned: number;
  readonly started: number;
  readonly completed: number;
  readonly censored: number;
  readonly failed: number;
  readonly notStarted: number;
  readonly completionRate: number;
  readonly plannedCompletionRate: number;
  readonly censoringRate: number;
  readonly p95CompletedMs: number | null;
  readonly limitMet: boolean;
}

/** Refuses a report that violates the reconciliation contract. */
function refuse(problem: string): never {
  throw new Error(
    `Erro: relatório de desempenho inválido: ${problem} — Solução: corrija o relatório sem remover tentativas e repita a reconciliação.`,
  );
}

function isCensored(outcome: AttemptOutcome): boolean {
  return outcome.startsWith("censored-");
}

function isFailed(outcome: AttemptOutcome): boolean {
  return outcome.startsWith("failed-");
}

function plannedUnits(plan: ReservePlan): Map<string, string> {
  return new Map(plan.planned.map((attempt) => [attempt.id, attempt.unit]));
}

function checkItem(
  planned: ReadonlyMap<string, string>,
  seen: Set<string>,
  item: { readonly id: string; readonly unit: string },
): void {
  const expected = planned.get(item.id);
  if (expected === undefined) refuse(`tentativa não planejada: ${item.id}`);
  if (seen.has(item.id)) refuse(`tentativa repetida: ${item.id}`);
  if (expected !== item.unit) refuse(`unidade divergente para ${item.id}`);
  seen.add(item.id);
}

function checkCompletedDeadline(attempt: z.output<typeof attemptSchema>): void {
  if (attempt.outcome === "completed" && attempt.elapsedMs > attempt.deadlineMs) {
    refuse(`tentativa concluída acima do prazo: ${attempt.id}`);
  }
}

function assertAttemptsCoverPlan(plan: ReservePlan, report: VillageReport): void {
  const planned = plannedUnits(plan);
  const seen = new Set<string>();
  for (const attempt of report.attempts) {
    checkItem(planned, seen, attempt);
    checkCompletedDeadline(attempt);
  }
  for (const pending of report.notStarted) {
    checkItem(planned, seen, pending);
  }
  for (const id of planned.keys()) {
    if (!seen.has(id)) refuse(`tentativa planejada ausente no relatório: ${id}`);
  }
}

function assertLimitClaim(plan: ReservePlan, report: VillageReport): void {
  const complete =
    report.notStarted.length === 0 &&
    report.attempts.length === plan.planned.length &&
    report.attempts.every((attempt) => attempt.outcome === "completed");
  if (report.claims.limitMet && !complete) {
    refuse("limite declarado como atendido com tentativa não concluída ou não iniciada");
  }
}

function rate(numerator: number, denominator: number): number {
  return denominator === 0 ? 0 : numerator / denominator;
}

function percentile95(values: readonly number[]): number | null {
  if (values.length === 0) return null;
  const sorted = values.toSorted((left, right) => left - right);
  return sorted[Math.ceil(0.95 * sorted.length) - 1] ?? null;
}

function summarize(plan: ReservePlan, report: VillageReport): VillageReconciliation {
  const started = report.attempts.length;
  const completedAttempts = report.attempts.filter((attempt) => attempt.outcome === "completed");
  const completed = completedAttempts.length;
  const censored = report.attempts.filter((attempt) => isCensored(attempt.outcome)).length;
  const failed = report.attempts.filter((attempt) => isFailed(attempt.outcome)).length;
  const planned = plan.planned.length;
  return {
    planned,
    started,
    completed,
    censored,
    failed,
    notStarted: report.notStarted.length,
    completionRate: rate(completed, started),
    plannedCompletionRate: rate(completed, planned),
    censoringRate: rate(censored, started),
    p95CompletedMs: percentile95(completedAttempts.map((attempt) => attempt.elapsedMs)),
    limitMet: report.claims.limitMet,
  };
}

/**
 * Reconciles a report with its frozen reserve plan.
 *
 * Refuses attempts outside the plan, missing or repeated attempts, completions
 * above their deadline, and a limit declared met while any planned attempt was
 * not completed. A p95 over completed attempts alone never removes a censored
 * attempt from the counts.
 */
export function reconcileVillageReport(
  planInput: unknown,
  reportInput: unknown,
): VillageReconciliation {
  const plan = reservePlanSchema.parse(planInput);
  const report = villageReportSchema.parse(reportInput);
  if (report.reserveId !== plan.reserveId || report.planHash !== plan.planHash) {
    refuse("relatório não corresponde ao plano congelado da reserva");
  }
  assertAttemptsCoverPlan(plan, report);
  assertLimitClaim(plan, report);
  return summarize(plan, report);
}
