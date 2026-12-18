# ADR 0028 — Rever versões com evidência privada

- **Status** — Proposto em MEM-02
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0023, S01, S06, PR 76

## Contexto

Um relato pode vir de uma testemunha, de alguém que o ouviu ou de alguém que o
modificou. A resposta de um NPC deve depender da versão que ele pôde ouvir, dos
registros que conserva e da credibilidade que atribui a quem falou.

## Decisão

Cada ouvinte direto de um `TELL` sobre um episódio considera o relato que foi
enunciado. Testemunhas que conservam seus detalhes mantêm sua versão. Relatos
guardam a origem técnica quando a cadeia foi preservada e o informante direto.
Relatos antigos sem origem rastreada compartilham a mesma contribuição.

A força bruta combina fidelidade do relato e confiança do ouvinte no informante
(`6500 + truncar(confiança / 4)`). Um segredo desconta 5%. A cada oito fatos de
diferença entre observações, a revisão desconta 100 pontos das evidências mais
antigas, até 1600. Dois relatos da mesma origem contam uma vez, com a versão
mais recente daquela origem. Preservam-se duas versões e até quatro origens
por versão. Uma versão passa de dúvida a aceita com força mínima 3000 e folga
mínima de 1000 sobre a alternativa. Empates têm ordem canônica.

A retratação é um novo relato do mesmo episódio e afeta então quem o ouviu. Um
`REFUSE` responde à acusação pelas regras de obrigação breve. A apreciação
social usa a declaração ouvida, e a intenção do autor só afeta sua própria
avaliação e a formulação do que foi dito. Sinais alimentam a percepção existente.

No intervalo, uma lembrança marcante pode perder os detalhes abaixo de 3000
pontos-base de fidelidade. Ela perde as versões e a faculdade de recontar o
episódio, conservando a impressão. A revisão adiciona campos opcionais à
continuidade. Cópias de campanhas anteriores são carregadas com a regra
preexistente e podem acumular evidência nova. O replay usa o protocolo 0.8.

## Consequências

- A mesma declaração pode circular de boa-fé ou por intenção deliberada. O
  personagem pode sustentar uma dúvida até receber evidência mais forte.
- Correções privadas criam divergências legítimas entre pessoas presentes
  na mesma cena. O limite de versões reduz armazenamento e pode descartar
  versões fracas que teriam se tornado relevantes depois.
- Os termos são heurísticos. Avaliação simbólica e casos controlados medem
  coerência e custo. Uma avaliação humana pode examinar plausibilidade.
- Reverta o PR 76 e seus replays associados juntos. Versões persistidas com
  campos novos precisam retornar ao export anterior ao PR para uso na versão
  de motor anterior.
