/** Distinguish invalid trajectories from resource caps and lost processes. */
import { z } from "zod";

const resource = z.enum([
  "censored-deadline",
  "censored-memory",
  "censored-operations",
  "censored-disk",
  "censored-operator",
]);
const fields = z.object({
  code: z.unknown().optional(),
  signal: z.unknown().optional(),
  message: z.unknown().optional(),
});
const unavailable = new Set([
  "EACCES",
  "EPERM",
  "EROFS",
  "EMFILE",
  "ENFILE",
  "EIO",
  "EPIPE",
  "ENODEV",
  "ENOENT",
]);

function technical(code: unknown, signal: unknown) {
  if (code === "ENOSPC" || code === "EDQUOT") return "censored-disk";
  if (code === "ENOMEM") return "censored-memory";
  if (typeof signal === "string" || unavailable.has(String(code))) return "failed-environment";
  return null;
}

/** Classify a private exception without copying its command line, paths or stack into the report. */
export function classifyPilotFailure(error: unknown) {
  const detail = fields.safeParse(error);
  if (!detail.success) return "failed-contract";
  const { code, signal, message } = detail.data;
  const issue = technical(code, signal);
  if (issue) return issue;
  if (typeof message !== "string") return "failed-contract";
  const reason = resource.safeParse(message);
  if (reason.success) return reason.data;
  if (/^Erro: PILOT_STORAGE_(DISK|FRAME)_LIMIT\b/u.test(message)) return "censored-disk";
  if (/browser has been closed|browser disconnected|page crashed|browser closed/iu.test(message))
    return "failed-environment";
  return "failed-contract";
}

/** Only known labels, never command arguments or absolute paths. */
export function failureReason(error: unknown) {
  const detail = fields.safeParse(error);
  if (!detail.success) return "UNKNOWN";
  const { message, code } = detail.data;
  if (typeof code === "string" && /^(?:ENOSPC|EDQUOT|ENOMEM|EIO|EPIPE|EACCES|ENOENT)$/u.test(code))
    return code;
  if (typeof message !== "string") return "UNKNOWN";
  const storage = /^Erro: (PILOT_STORAGE_[A-Z_]{1,36}) — /u.exec(message);
  if (storage?.[1]) return storage[1];
  if (resource.safeParse(message).success) return message;
  const known = [
    "REFERENCE",
    "REPLAY",
    "JUNE_SEAL",
    "END_SEAL",
    "TRAJECTORY",
    "VIEW",
    "OBSERVER",
    "BOUNDARY",
    "BOUNDARY_COUNT",
  ];
  return known.includes(message) ? message : "UNKNOWN";
}
