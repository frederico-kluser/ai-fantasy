/** Shared final draw after the last private adjustment to perceived utility. */
import { err, ok, type Result } from "../domain/result.ts";
import { drawAddress, drawVillage } from "./draws.ts";
import type {
  VillageProposalDraw,
  VillageRiskPanel,
  VillageActionProposal,
  VillageRiskError,
} from "./risk-schema.ts";

export function drawConduct(
  panel: VillageRiskPanel,
  lottery: VillageProposalDraw,
): Result<VillageActionProposal, VillageRiskError> {
  const { key, cause } = lottery;
  const address = drawAddress({
    domain: "DIRECT_CHOICE",
    purpose: 84,
    entity: panel.resident,
    instant: panel.at,
    cause,
    position: 0,
  });
  const weights = panel.groups.map((group) => group.weight);
  const result = drawVillage(key, address, { kind: "WEIGHTED", weights });
  if (!result.ok) return err({ code: "INVALID_DRAW" });
  const { outcome, receipt } = result.value;
  const selected = panel.groups[outcome]?.members[0];
  if (!selected) return err({ code: "INVALID_DRAW" });
  return ok({ panel, selected, receipt });
}
