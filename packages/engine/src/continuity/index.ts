/** Public operations and persisted data of a continuing campaign (overview §3.2 and §8). */
export { createSlice, type SliceCreation } from "./create.ts";
export { endSlice, type ContinuityError } from "./end.ts";
export type { CampaignCharacter } from "./character.ts";
export {
  campaignSchema,
  CAMPAIGN_FORMAT_VERSION,
  continuationSetupSchema,
  sliceSetupSchema,
  timeGapSchema,
  type CampaignState,
  type ContinuationSetup,
  type SliceSetup,
  type TimeGap,
} from "./schema.ts";
