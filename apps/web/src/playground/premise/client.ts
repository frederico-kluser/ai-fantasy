import { premiseResponseSchema, type PremiseRequest, type PremiseResponse } from "@ai-fantasy/ai";
import { err, ok, type Result } from "@ai-fantasy/engine";
import { z } from "zod";

const ERROR_RESPONSE = z.object({ error: z.object({ message: z.string() }) });
const MANUAL = "Preencha a ficha manualmente ou tente novamente.";

/** Reads a premise through the local server and validates its response. */
export async function requestPremise(
  input: PremiseRequest,
  signal: AbortSignal,
): Promise<Result<PremiseResponse, string>> {
  try {
    const response = await fetch("/api/som/premise", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
      signal,
    });
    const body: unknown = await response.json();
    if (!response.ok) {
      const detail = ERROR_RESPONSE.safeParse(body);
      return err(detail.success ? detail.data.error.message : MANUAL);
    }
    const decoded = premiseResponseSchema.safeParse(body);
    return decoded.success ? ok(decoded.data) : err(`Resposta inválida do servidor. ${MANUAL}`);
  } catch {
    return err(`Falha na conexão com o servidor local. ${MANUAL}`);
  }
}
