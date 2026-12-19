/**
 * Parameters and bodies of the local village storage routes. Numbers are
 * parsed only when they are canonical non-negative decimal integers; block
 * digests are 16 lowercase hexadecimal digits. Every value is validated before
 * any disk access.
 */
import { z } from "zod";

import type { VillageCampaignId } from "@ai-fantasy/engine";

const unsignedInteger = /^(?:0|[1-9][0-9]*)$/;
const positiveInteger = /^[1-9][0-9]*$/;

export const storageDigestSchema = z.string().regex(/^[0-9a-f]{16}$/);

/** Campaign id in the path: a safe non-negative integer. */
export const storageCampaignIdSchema = z
  .string()
  .regex(unsignedInteger)
  .transform(Number)
  .pipe(z.number().int().min(0).max(Number.MAX_SAFE_INTEGER))
  .transform((value) => value as VillageCampaignId);

/** Revision in the path: a safe positive integer. */
export const storageRevisionSchema = z
  .string()
  .regex(positiveInteger)
  .transform(Number)
  .pipe(z.number().int().min(1).max(Number.MAX_SAFE_INTEGER));

/** Header of every publication and retry: a stable, path-safe key. */
export const storageIdempotencyKeySchema = z.string().regex(/^[A-Za-z0-9._:-]{1,128}$/);

/** Parameters of the campaign routes. */
export const storageCampaignParams = z.strictObject({
  campaignId: storageCampaignIdSchema,
});

/** Parameters of one uploaded or read block. */
export const storageBlockParams = z.strictObject({
  campaignId: storageCampaignIdSchema,
  digest: storageDigestSchema,
});

/** Parameters of one committed revision read. */
export const storageRevisionParams = z.strictObject({
  campaignId: storageCampaignIdSchema,
  revision: storageRevisionSchema,
});

/** Body that confirms a revision: expected pointer and ordered block digests. */
export const storagePublishBody = z.strictObject({
  expectedRevision: z.int().min(0),
  blocks: z.array(storageDigestSchema).min(1),
});
