/** Reads evaluation data from the same JSONL that the session screen saves. */
import { err, ok, parseSessionLog, type Result } from "@ai-fantasy/engine";
import { z } from "zod";

import { readSlice, type CampaignListing } from "../sessions/api.ts";
import { sceneTelemetry, type SceneTelemetry } from "./metrics.ts";
import { blankRatings, evaluationSchema } from "./ratings.ts";

const graded = z.object({ presentation: z.object({ evaluation: evaluationSchema }) });

/** Derives a single slice's observations from a validated session log. */
export function archiveTelemetry(text: string): Result<SceneTelemetry, string> {
  const parsed = parseSessionLog(text);
  if (!parsed.ok) {
    return err(`A gravação contém uma linha inválida (${String(parsed.error.line)}).`);
  }
  const ratings = graded.safeParse(parsed.value.header).data?.presentation.evaluation;
  return ok(sceneTelemetry(parsed.value.entries, ratings ?? blankRatings()));
}

async function campaignTelemetry(
  campaign: CampaignListing,
): Promise<Result<SceneTelemetry[], string>> {
  const slices = await Promise.all(
    campaign.sliceIds.map(async (slice) => {
      const result = await readSlice({
        campaign: campaign.id,
        title: campaign.title,
        slice,
        saved: true,
      });
      return result.ok
        ? archiveTelemetry(result.value)
        : err(result.error.problems[0]?.message ?? "O servidor não devolveu a fatia.");
    }),
  );
  const failed = slices.find((slice) => !slice.ok);
  return failed ?? ok(slices.flatMap((slice) => (slice.ok ? [slice.value] : [])));
}

/** Reads the selected campaigns and reports an error if any of their slices cannot be read. */
export async function groupTelemetry(
  campaigns: readonly CampaignListing[],
): Promise<Result<SceneTelemetry[], string>> {
  const groups = await Promise.all(campaigns.map(campaignTelemetry));
  const failed = groups.find((group) => !group.ok);
  return failed ?? ok(groups.flatMap((group) => (group.ok ? group.value : [])));
}
