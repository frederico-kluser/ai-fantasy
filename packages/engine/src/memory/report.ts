/** Resolves the declared version before updating a hearer's private evidence. */
import { bondToward } from "../character/bonds.ts";
import type { CharacterState } from "../character/state.ts";
import { toBp, type Bp } from "../domain/bp.ts";
import type { CharacterId, FactId } from "../domain/ids.ts";
import { div, mulBp } from "../domain/math.ts";
import { mergeClaim, type ClaimEvidence } from "./beliefs.ts";
import { createCopy, type FactCopy } from "./copy.ts";
import type { Fact } from "./fact.ts";

export interface Report {
  readonly episode: Fact;
  readonly speaker: CharacterId;
  readonly heardAt: FactId;
  readonly source: FactCopy;
  readonly offenders: readonly CharacterId[];
  readonly topic: "EVENT" | "RUMOR" | "SECRET";
}

export function sameAccount(a: readonly CharacterId[], b: readonly CharacterId[]): boolean {
  return a.length === b.length && a.every((id, index) => id === b[index]);
}

function lineageOf(report: Report): Pick<ClaimEvidence, "origin" | "version"> {
  const { source, speaker, heardAt, offenders } = report;
  const previous = source.belief?.evidence.find((claim) => sameAccount(claim.offenders, offenders));
  if (previous !== undefined) return { origin: previous.origin, version: previous.version };
  const legacyRelay =
    source.perspective === "TOLD" &&
    sameAccount(source.falseOffenders ?? report.episode.offenders, offenders);
  return { origin: legacyRelay ? null : speaker, version: heardAt };
}

function supportOf(report: Report, reader: CharacterState): Bp {
  const trust = bondToward(reader.bonds, report.speaker).axes.trust;
  const credibility = 6500 + div(trust, 4);
  const accuracy = report.topic === "SECRET" ? 9500 : 10000;
  return toBp(mulBp(mulBp(report.source.fidelity, credibility), accuracy));
}

/** Preserves a witness account and considers a new claim only for this hearer. */
export function receiveReport(
  report: Report,
  reader: CharacterState,
  held: FactCopy | undefined,
  importance: Bp,
): FactCopy {
  if (held?.perspective === "DIRECT" && held.detailsFaded !== true) return held;
  const belief = mergeClaim(held?.belief?.evidence ?? [], {
    ...lineageOf(report),
    heardAt: report.heardAt,
    heardFrom: report.speaker,
    offenders: report.offenders,
    strength: supportOf(report, reader),
  });
  const copy = createCopy(
    report.episode.id,
    { perspective: "TOLD", tellerFidelity: report.source.fidelity, reportedBy: report.speaker },
    toBp(Math.max(held?.importance ?? 0, importance)),
    sameAccount(belief.offenders, report.episode.offenders) ? null : belief.offenders,
  );
  return { ...copy, belief };
}
