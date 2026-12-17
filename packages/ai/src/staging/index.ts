/** Public data, package building and orchestration of staged lines. */
export {
  stagingPackageSchema,
  textRenderRecordSchema,
  textRenderRequestSchema,
  textRenderResultSchema,
  type StagingPackage,
  type TextRenderRecord,
  type TextRenderRequest,
  type TextRenderResult,
} from "./schema.ts";
export {
  possibleInventedFact,
  readyText,
  renderText,
  textBudgetReached,
  type TextBudget,
  type TextModelSource,
} from "./render.ts";
export { buildStagingPackage, type StagingContext, type StagingInput } from "./package.ts";
export type { EarlierLine } from "./facts.ts";
