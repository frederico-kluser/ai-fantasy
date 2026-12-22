# POP-02 — Criar famílias e vínculos de cuidado possíveis

[Etapa 05 · Fundar uma vila que funciona sozinha](<../../../ROADMAP.md#pop>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 034 de 136.
- **Pré-requisito** — [POP-01](<POP-01.md>) integrada e comprovada.
- **Branch** — `feat/pop-02-compose-kinship-graphs`.
- **Título do PR** — `feat(pop): compose kinship graphs`.
- **Área prevista** — `kernels/foundation`, `kernels/households`, `crates/world-schema`.

## História e escopo

Quem recebe um mundo precisa encontrar pessoas com história, lugar, vínculos e meios para viver desde a primeira revisão.

- **Entrada** — Cadastro fundador e restrições de ascendência, cuidado e tamanho doméstico.
- **Entrega** — Grafo familiar temporal com responsabilidades atribuídas ou conflito mínimo de fundação.
- **Referências** — [Fundação](<../../engineering/village-foundation.md>) · [Contatos](<../../engineering/village-contacts.md>) · [Primeiro mês](<../../engineering/village-first-month.md>).

## Funcionamento

Formar grupos domésticos respeitando idade, parentesco, capacidade de cuidado e preferências declaradas. Separar ascendência, responsabilidade e convivência. Detectar ciclos e situações sem solução. Emitir o vínculo equivalente para cada lado quando a relação for recíproca.

## Testes obrigatórios

1. Gerar um lar com dois cuidadores e três dependentes e conferir os lados.
2. Impor uma relação circular de ascendência e rejeitar a fundação.
3. Gerar uma coorte sem cuidadores elegíveis e registrar inviabilidade sem inventar pessoas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Zero ciclos de ascendência, vínculos obrigatórios órfãos ou pessoas criadas fora do censo.
- [ ] A contagem por função corresponde às alocações e permite cuidadores sem parentesco.
- [ ] O número de pessoas permanece inalterado quando a composição é inviável e a decisão identifica a restrição de cuidado.

## Evidência e retomada

Publicar o grafo mínimo e motivo de cada atribuição. Se não houver solução, revisar a receita explicitamente e preservar o caso recusado.

**Bloqueio.** Qualquer pendência em `POP-02` impede [POP-03](<POP-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
