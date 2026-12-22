/** Archive one terminal occurrence. Only a receipt conveys it to another resident. */
import { err, ok, type Result } from "../domain/result.ts";
import {
  consolidateArchiveFact,
  recordArchiveNews,
  type ArchiveNews,
  type ArchiveReader,
  type VillageArchive,
} from "./archive.ts";
import type { Instant } from "./calendar.ts";
import type { ResidentId } from "./ids.ts";
import type { Plan } from "./mortality-schema.ts";
import type { DeathEvent, MortalityContext, MortalityError } from "./mortality-types.ts";

type Publication = Result<VillageArchive, MortalityError>;
const allegedVersion = { version: 1, origin: "DIRECT_HISTORY" } as const;
type Notice = Plan["messages"][number];

function record(ctx: MortalityContext, death: DeathEvent) {
  const { resident, at } = death;
  const readers: ArchiveReader[] = [{ kind: "ARCHIVIST" }];
  for (const { id } of ctx.foundation.identities.residents) {
    if (id !== resident) readers.push({ kind: "RESIDENT", resident: id });
  }
  return consolidateArchiveFact(ctx.archive, {
    kind: "DEATH",
    occurredAt: at,
    consolidatedAt: at,
    author: { kind: "AUTHORITY", authority: "ENGINE" },
    participants: [resident],
    causes: [],
    fields: [
      {
        attribute: "DEATH_NOTICE",
        value: 1,
        subject: { kind: "RESIDENT", resident },
        origin: "DIRECT_HISTORY",
        cause: null,
        readers,
        visibleAt: at,
      },
    ],
  });
}

function forward(
  base: VillageArchive,
  inbox: Map<ResidentId, ArchiveNews>,
  messages: Notice[],
): Publication {
  let archive = base;
  for (const { source, recipient, at } of messages) {
    const copy = inbox.get(source);
    if (copy === undefined || copy.receipt.receivedAt >= at) return err({ code: "INVALID_NOTICE" });
    const next = recordArchiveNews(archive, {
      source: { kind: "NEWS", news: copy.id },
      receipt: { resident: recipient, receivedAt: at },
      allegedVersion,
    });
    if (!next.ok) return err({ code: "ARCHIVE_FAILURE" });
    archive = next.value.archive;
    if (!inbox.has(recipient)) inbox.set(recipient, next.value.news);
  }
  return ok(archive);
}

/** Receipts propagate the original perception. No living relative is a witness by default. */
export function publishDeath(
  ctx: MortalityContext,
  plan: Plan,
  death: DeathEvent | null,
  cut: Instant,
): Publication {
  const messages = plan.messages
    .filter((row) => row.at <= cut)
    .sort((a, b) => a.at - b.at || a.source - b.source || a.recipient - b.recipient);
  if (death === null)
    return messages.length === 0 ? ok(ctx.archive) : err({ code: "INVALID_NOTICE" });
  const fact = record(ctx, death);
  if (!fact.ok) return err({ code: "ARCHIVE_FAILURE" });
  const inbox = new Map<ResidentId, ArchiveNews>();
  let archive = fact.value.archive;
  for (const resident of plan.witnesses.sort((a, b) => a - b)) {
    const next = recordArchiveNews(archive, {
      source: {
        kind: "FACT",
        fact: fact.value.fact.id,
        perspective: "DIRECT",
        perceivedAt: death.at,
      },
      receipt: { resident, receivedAt: death.at },
      allegedVersion,
    });
    if (!next.ok) return err({ code: "ARCHIVE_FAILURE" });
    archive = next.value.archive;
    inbox.set(resident, next.value.news);
  }
  return forward(archive, inbox, messages);
}
