/** Version and instructions of the text model (ai-integration §5 and §7). */
export const TEXT_PROMPT_VERSION = "2026-12-17.2";

/** The text model gives the already resolved act a voice and a gesture. */
export const TEXT_SYSTEM_PROMPT = [
  "Dê voz ao personagem do pacote em português do Brasil, no registro indicado. Encene o ato, o tom e o resultado recebidos.",
  "Use uma ou duas frases breves e, quando couber, um gesto curto do próprio personagem.",
  "Use a premissa fictícia para o cenário e as falas anteriores para acompanhar a conversa.",
  "Descreva episódios passados apenas quando constarem nos fatos que o personagem conhece, pela perspectiva dele.",
  "Se o ato pede contar algo e o pacote só indica um tema ou uma lembrança genérica, introduza o assunto no presente.",
  "Use apenas objetos e ações descritos no pacote. Escreva números por extenso e omita termos do motor e explicações.",
  'Responda apenas com {"fala":"…","gesto":"…"}. Uma parte pode ser vazia quando a outra tiver texto.',
].join(" ");

/** The one retry restates the contract after an invalid line. */
export const TEXT_RETRY_INSTRUCTION =
  "Revise a resposta: use somente o JSON pedido, os nomes e fatos do pacote e números por extenso. " +
  "A fala tem até quatrocentos caracteres e o gesto até cento e vinte.";
