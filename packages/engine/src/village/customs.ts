/** Trace each public response back to an individual's own history (CUL-01, ADR 0088). */
import { err, ok, type Result } from "../domain/result.ts";
import type { Instant } from "./calendar.ts";
import { decide } from "./custom-decision.ts";
import { notices } from "./custom-evidence.ts";
import {
  journal,
  question,
  type Decision,
  type Notice,
  type Scope,
  type VillageCustomConduct,
  type VillageCustomContext,
  type VillageCustomError,
  type VillageCustomHistory,
} from "./custom-schema.ts";
import { openScope, ownMemberships, validJournal } from "./custom-scope.ts";

export type {
  VillageCustomConduct,
  VillageCustomContext,
  VillageCustomError,
  VillageCustomHistory,
  VillageCustomRequest,
} from "./custom-schema.ts";

function replay(scope: Scope, rows: Notice[], at: Instant) {
  const decisions: Decision[] = [];
  const latest = new Map<number, Notice>();
  let cursor = 0;
  for (const row of scope.input.occasions.sort((a, b) => a.at - b.at)) {
    if (row.at > at) break;
    let next = rows[cursor];
    while (next && next.at <= row.at) {
      latest.set(next.norm, next);
      cursor += 1;
      next = rows[cursor];
    }
    const decision = decide(scope, row, latest);
    if (!decision) return null;
    decisions.push(decision);
  }
  return decisions;
}

/** Rebuild private choices through a closed instant without modifying learning or consent. */
export function villageCustomsAt(
  context: VillageCustomContext,
  raw: unknown,
  at: Instant,
): Result<VillageCustomHistory, VillageCustomError> {
  const parsed = journal.safeParse(raw);
  if (!parsed.success || !validJournal(parsed.data)) return err({ code: "INVALID_CUSTOMS" });
  const scope = openScope(context, parsed.data, at);
  if (!scope) return err({ code: "INVALID_CONTEXT" });
  const rows = notices(scope, at);
  const decisions = rows ? replay(scope, rows, at) : null;
  if (!rows || !decisions) return err({ code: "INVALID_EVIDENCE" });
  const memberships = ownMemberships(scope, at);
  return ok({
    formatVersion: 1,
    at,
    resident: parsed.data.resident,
    memberships,
    notices: rows,
    decisions,
  });
}

/** The coordinator authenticates the observer. An absent action has no public explanation. */
export function readVillageCustomConduct(
  history: VillageCustomHistory,
  raw: unknown,
): Result<readonly VillageCustomConduct[], VillageCustomError> {
  const questionAt = question.safeParse(raw);
  if (!questionAt.success || questionAt.data.at > history.at) return err({ code: "INVALID_READ" });
  const { observer, at } = questionAt.data;
  const seen: VillageCustomConduct[] = [];
  for (const row of history.decisions) {
    if (row.at > at || row.action === "WAIT" || !row.witnesses.includes(observer)) continue;
    const { meeting, practice, action } = row;
    seen.push({ resident: history.resident, at: row.at, meeting, practice, action });
  }
  return ok(seen);
}
