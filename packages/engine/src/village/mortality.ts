/** Terminal occurrence and pending handoff (VID-06, ADR 0061). */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { familyAt } from "./family.ts";
import { rightsOfResident } from "./housing.ts";
import { holderBalances } from "./ledger.ts";
import { publishDeath } from "./mortality-news.ts";
import { firstExit, mortalityRisk } from "./mortality-risk.ts";
import { mortalitySchema, type Plan } from "./mortality-schema.ts";
import type {
  ActivityStatus,
  DeathEvent,
  MortalityContext,
  MortalityError,
  VillageEstate,
  VillageMortality,
} from "./mortality-types.ts";
import { mortalityProblem } from "./mortality-validate.ts";

export * from "./mortality-types.ts";
export { MORTALITY_FORMAT_VERSION, type MortalityRequest } from "./mortality-schema.ts";

function status(
  row: Plan["activities"][number],
  at: Instant,
  dead: boolean,
): ActivityStatus["status"] {
  if (row.until <= at) return "COMPLETED";
  if (dead) return row.from < at ? "INTERRUPTED" : "CANCELLED";
  return row.from <= at ? "ACTIVE" : "PLANNED";
}

function activities(plan: Plan, at: Instant, terminal: DeathEvent | null): ActivityStatus[] {
  const end = terminal?.at ?? at;
  return plan.activities
    .sort((a, b) => a.from - b.from || a.eventId - b.eventId)
    .map((row) => ({
      eventId: row.eventId,
      status: status(row, end, terminal !== null),
      seconds: Math.max(0, Math.min(row.until, end) - row.from),
    }));
}

function estate(
  ctx: MortalityContext,
  plan: Plan,
  death: DeathEvent,
  agenda: ActivityStatus[],
): VillageEstate {
  const { resident, fact, at } = death;
  const { ledger } = ctx;
  const accounts = ledger.accounts
    .filter(({ holder }) => holder.kind === "RESIDENT" && holder.resident === resident)
    .map((row) => row.account);
  const balances = holderBalances(ledger, { kind: "RESIDENT", resident });
  const rights = rightsOfResident(ctx.housing, resident, at);
  const obligations = ledger.obligations.filter(
    (row) =>
      row.outstanding > 0 && (accounts.includes(row.debtor) || accounts.includes(row.creditor)),
  );
  const completed = new Set(
    agenda.filter((row) => row.status === "COMPLETED").map((row) => row.eventId),
  );
  const payments = plan.payments
    .filter((row) => completed.has(row.eventId))
    .sort((a, b) => a.at - b.at || a.eventId - b.eventId);
  const dependents = familyAt(ctx.family, resident, ctx.life.instant)?.dependents ?? [];
  return { resident, death: fact, accounts, balances, rights, obligations, payments, dependents };
}

/** Replays the validated opening through a cut. The original books are never mutated.
 * Keep the same opening and episode identity when moving the cut. A terminal result
 * retains the unpaid claims and active care links until their separate resolution.
 */
export function mortalityAt(
  ctx: MortalityContext,
  raw: unknown,
  at: Instant,
): Result<VillageMortality, MortalityError> {
  const parsed = mortalitySchema.safeParse(raw);
  if (!parsed.success) return err({ code: "INVALID_MORTALITY" });
  const plan = parsed.data;
  const problem = mortalityProblem(ctx, plan, at);
  if (problem !== null) return err(problem);
  const from = ctx.life.instant;
  const risk = mortalityRisk(ctx.life, plan, at);
  if (!risk.ok) return risk;
  const exit = firstExit(plan, from, risk.value);
  if (!exit.ok) return exit;
  const terminal = exit.value;
  const news = publishDeath(ctx, plan, terminal, at);
  if (!news.ok) return news;
  const agenda = activities(plan, at, terminal);
  return ok({
    formatVersion: 1,
    resident: plan.resident,
    from,
    at,
    risk: risk.value,
    terminal,
    agenda,
    estate: terminal === null ? null : estate(ctx, plan, terminal, agenda),
    archive: news.value,
  });
}

/** Eligibility for a new proposal at a known instant. No action starts on the terminal second. */
export function canActAt(result: VillageMortality, at: Instant): boolean {
  return (
    Number.isSafeInteger(at) &&
    at >= result.from &&
    at <= result.at &&
    (result.terminal === null || at < result.terminal.at)
  );
}
