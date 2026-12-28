# ORG-01 — Aprender e contestar costumes

[Etapa 11 · Simular cultura, organização e inovação](<../../../ROADMAP.md#org>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 081 de 136.
- **Pré-requisito** — [TRC-08](<TRC-08.md>) integrada e comprovada.
- **Branch** — `feat/org-01-transmit-cultural-practices`.
- **Título do PR** — `feat(org): transmit cultural practices`.
- **Área prevista** — `kernels/society`, `kernels/technology`, `kernels/institutions`.

## Trabalho anterior

**O que já foi feito.** O [registro de CUL-01](<CUL-01.md#retomada-do-protótipo-arquivado>) preserva a referência do protótipo. Há regras de transmissão de costumes, testes e um ensaio com 242 situações. O [#158](https://github.com/frederico-kluser/ai-fantasy/pull/158) foi encerrado sem integrar a implementação.

**O que falta.** Separar o efeito da presença e o da aprovação. Repetir os cenários no motor nativo e demonstrar que mudar de grupo preserva os fatos passados. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem estuda mudanças sociais precisa ver quem sabia de uma prática, quem tinha autoridade e quem pagou o custo da transformação.

- **Entrada** — Associação por período, práticas conhecidas, pressões e condutas testemunhadas.
- **Entrega** — Decisões explicadas por aprendizagem, preferência ou coerção e sua versão pública.
- **Referências** — [Aprendizagem](<../../engineering/village-skills.md>) · [Regressão do inventor](<../retomada-2026-12-22-inventor.patch>) · [E2](<../../../ROADMAP.md#e2>).

## Funcionamento

Registrar pertencimento por período e exposição por testemunho. Ponderar experiência, influência externa, aprovação privada e coerção como causas distintas. Verificar se o exemplo foi visto e compreendido. Conservar conduta pública sem revelar concordância pessoal.

## Testes obrigatórios

1. Repetir os 242 casos herdados de gestos, recusas e espera com perfil equivalente.
2. Retirar um membro do grupo e observar os dois lados da data.
3. Opor duas normas e conferir a ação e sua causa diante de uma testemunha.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada conduta identifica evidência disponível, pressão ou experiência própria. O público não recebe aprovação privada.
- [ ] Nenhuma alteração de grupo modifica uma decisão anterior à mudança.
- [ ] As 242 situações possuem resultado individual comparável ou divergência formalmente resolvida antes do aceite.

## Evidência e retomada

Conservar a matriz por caso, origem e observador. Rever a vigência dos vínculos em qualquer desvio retroativo.

**Bloqueio.** Qualquer pendência em `ORG-01` impede [ORG-02](<ORG-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
