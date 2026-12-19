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
