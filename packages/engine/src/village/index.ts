/**
 * Public data and operations of the village time and identity contract
 * (village.md §3.2 and §3.4, ADR 0034, TEM-01).
 */
export {
  compareCivilDates,
  dateOfInstant,
  instantOfDate,
  toInstant,
  HORIZON_DAYS,
  HORIZON_SECONDS,
  HORIZON_YEARS,
  SECONDS_PER_DAY,
  SUPPRESSED_BIRTHDAY_RULES,
  type CalendarSet,
  type CalendarVersion,
  type CalendarVersionId,
  type CampaignEpoch,
  type CivilDate,
  type DateLookup,
  type Instant,
  type SuppressedBirthdayRule,
  type TimeError,
} from "./calendar.ts";
export {
  allocateVillageFact,
  emptyVillageIdentity,
  registerHousehold,
  registerPlace,
  registerResident,
  type EntityRegistration,
  type HouseholdId,
  type HouseholdIdentity,
  type IdentityError,
  type PlaceIdentity,
  type ResidentId,
  type ResidentIdentity,
  type ResidentRegistration,
  type VillageFactId,
  type VillageIdentityRegistry,
  type VillagePlaceId,
} from "./ids.ts";
export {
  ageInYears,
  birthdayInYear,
  contractDeadline,
  emptyOccurrences,
  processBirthday,
  processDeadline,
  type BirthdayClaim,
  type BirthdayOccurrence,
  type Deadline,
  type DeadlineInput,
  type OccurrenceLedger,
} from "./events.ts";
export {
  calendarSetSchema,
  campaignEpochSchema,
  civilDateSchema,
  instantSchema,
  parseCalendarSet,
  parseIdentityRegistry,
  villageIdentityRegistrySchema,
} from "./schema.ts";
export {
  DRAW_ADDRESS_VERSION,
  DRAW_DOMAINS,
  MAX_DRAW_ATTEMPTS,
  claimDraw,
  compareDrawAddresses,
  drawAddress,
  drawVillage,
  emptyDrawLedger,
  encodeDrawAddress,
  type DrawAddress,
  type DrawClaim,
  type DrawDomain,
  type DrawError,
  type DrawKey,
  type DrawLedger,
  type DrawReceipt,
  type DrawResult,
  type DrawSpec,
  type DrawSupport,
} from "./draws.ts";
export { philox4x32_10, type PhiloxCounter, type PhiloxKey, type PhiloxOutput } from "./philox.ts";
export {
  DEFAULT_SCHEDULE_LIMITS,
  MAX_EVENT_REVISION,
  SCHEDULE_PHASES,
  cancelEvent,
  compareScheduleEntries,
  emptyAgenda,
  nextEntry,
  rescheduleEvent,
  scheduleEvent,
  type CancelOutcome,
  type CancelRequest,
  type CancelledSchedule,
  type RescheduleRequest,
  type ScheduleAction,
  type ScheduleAgenda,
  type ScheduleCause,
  type ScheduleEntry,
  type ScheduleError,
  type ScheduleErrorCode,
  type ScheduleLimits,
  type SchedulePhase,
  type ScheduleRequest,
  type ScheduleRule,
  type ScheduleRun,
} from "./schedule.ts";
export { runInstant } from "./schedule-run.ts";
export {
  advanceVillage,
  createPassiveCounter,
  createVillageAdvanceState,
  setOperatorPause,
  type PassiveCounter,
  type PassiveCounterId,
  type PassiveThreshold,
  type PassiveThresholdDirection,
  type ThresholdCrossing,
  type VillageAdvanceError,
  type VillageAdvanceErrorCode,
  type VillageAdvanceFoundation,
  type VillageAdvanceOptions,
  type VillageAdvanceOutcome,
  type VillageAdvanceRecord,
  type VillageAdvanceResult,
  type VillageAdvanceState,
  type VillageAdvanceWake,
  type VillageDecision,
  type VillageRule,
  type VillageRuleView,
} from "./advance.ts";
export {
  TRANSACTION_INT_MAX,
  TRANSACTION_TIE_BREAK_CAUSE,
  TRANSACTION_TIE_BREAK_PURPOSE,
  createTransactionState,
  runTransaction,
  type AccountId,
  type EffectId,
  type OperationId,
  type ReservationId,
  type ReserveLine,
  type ResourceId,
  type TransactionBalance,
  type TransactionConflict,
  type TransactionContract,
  type TransactionEffect,
  type TransactionEffectHeader,
  type TransactionEntryKind,
  type TransactionError,
  type TransactionErrorCode,
  type TransactionFoundation,
  type TransactionInput,
  type TransactionIntention,
  type TransactionLine,
  type TransactionOutcome,
  type TransactionReceipt,
  type TransactionReceiptStatus,
  type TransactionReservation,
  type TransactionResource,
  type TransactionShock,
  type TransactionState,
  type TransferLine,
} from "./transactions.ts";
export * from "./archive.ts";
export {
  indexVillageEpisodes,
  villageEpisodeAt,
  type VillageEpisodeDetail,
  type VillageEpisodeError,
  type VillageEpisodeHistory,
  type VillageEpisodeIndex,
  type VillageHistoricalFact,
  type VillageMemoryEpisode,
} from "./episodes.ts";
export * from "./claims.ts";
export {
  archiveProjectionSchema,
  parseVillageArchive,
  villageArchiveSchema,
} from "./archive-schema.ts";
export * from "./checkpoint.ts";
export * from "./foundation.ts";
export * from "./storage.ts";
export { parseVillageFoundation, villageFoundationSchema } from "./foundation-schema.ts";
export * from "./ledger.ts";
export * from "./family.ts";
export * from "./life.ts";
export * from "./needs.ts";
export * from "./emotions.ts";
export * from "./formation.ts";
export * from "./inference.ts";
export * from "./reflections.ts";
export * from "./health.ts";
export * from "./births.ts";
export * from "./visits.ts";
export { parseVillageVisits, villageVisitsSchema } from "./visits-schema.ts";
export { checkEncounter, decideEncounter, openEncounter } from "./encounter.ts";
export { advanceEncounter } from "./encounter-advance.ts";
export {
  ENCOUNTER_CAST_LIMIT,
  encounterCharacterOf,
  encounterResidentOf,
  projectEncounterParticipants,
} from "./encounter-projection.ts";
export { parseEncounterExternalEvents, encounterExternalEventSchema } from "./encounter-schema.ts";
export {
  ENCOUNTER_ERROR_CODES,
  ENCOUNTER_EXTERNAL_KINDS,
  ENCOUNTER_FORMAT_VERSION,
  ENCOUNTER_PROJECTION_POLICY_INPUT,
  ENCOUNTER_PROJECTION_VERSION,
  awaitingOfEncounter,
  type EncounterActFact,
  type EncounterAdvanceOutcome,
  type EncounterAdvanceRequest,
  type EncounterAdvanceResult,
  type EncounterArrival,
  type EncounterCharge,
  type EncounterDecided,
  type EncounterDecisionResult,
  type EncounterError,
  type EncounterErrorCode,
  type EncounterExitFact,
  type EncounterExternalEvent,
  type EncounterExternalFact,
  type EncounterExternalKind,
  type EncounterGroups,
  type EncounterListener,
  type EncounterPending,
  type EncounterProjection,
  type EncounterProjectionPolicy,
  type EncounterProjectionRequest,
  type EncounterSilenceFact,
  type EncounterState,
  type EncounterTemporalFact,
  type EncounterUrgency,
  type OpenEncounterInput,
} from "./encounter-types.ts";
export {
  recordEncounterAct,
  recordEncounterExit,
  recordEncounterExternal,
  recordEncounterSilence,
  type EncounterActRecord,
  type EncounterArchiveFact,
  type EncounterExitRecord,
  type EncounterInterruptionRecord,
  type EncounterSilenceRecord,
} from "./encounter-archive.ts";
export * from "./branch.ts";
export * from "./housing.ts";
export * from "./routines.ts";
export * from "./economy.ts";
export * from "./mortality.ts";
export * from "./production.ts";
export * from "./market.ts";
export * from "./payroll.ts";
export * from "./values.ts";
export * from "./leisure.ts";
export * from "./budget.ts";
export * from "./material-goals.ts";
export * from "./goals.ts";
export * from "./outcomes.ts";
export * from "./risk.ts";
export * from "./plans.ts";
export * from "./skills.ts";
export * from "./principles.ts";
export * from "./population.ts";
export * from "./contacts.ts";
export * from "./exchanges.ts";
export * from "./relationships.ts";
export * from "./customs.ts";
export * from "./year.ts";

/** ECO-06 · bilateral loans, installment rights and missed payments. */
export * from "./credit.ts";
