/**
 * Public entry of the village visits, presence and local encounters contract
 * (village.md §3.4, ADR 0042, LAR-02). Agenda stays, logical moves, meeting
 * attention, the presence index and meeting memories are pure value
 * operations; persistence and presentation belong to later tasks.
 */
export * from "./visits-types.ts";
export { emptyVillageVisits, planMeeting, planMove, planStay } from "./visits-plan.ts";
export { checkVillageVisits } from "./visits-check.ts";
export {
  agendaOfResident,
  commonMeetingOptions,
  meetingsOfResident,
  movesOfResident,
  presenceIndex,
  presenceOfResidentAt,
  presentResidentsAtPlace,
} from "./visits-query.ts";
export { recordMeetingMemories } from "./visits-memory.ts";
