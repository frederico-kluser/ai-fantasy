# RET-04 — Recompor o cotidiano e a vida mental

Execute apenas RET-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-03, DIL-03
- **Branch** — `feat/ret-04-reconstruct-daily-interactions-and-private-memories`
- **Título do PR** — `feat(return): reconstruct daily interactions and private memories`

## Objetivo

Recompor o cotidiano e a vida mental. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Preencha rotinas, encontros, lazer, repouso, conflitos, pensamentos, afetos e aprendizagem com o mesmo repertório da cidade direta. Respeite o que era conhecido no instante e as oportunidades anteriores aos grandes eventos.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Cronologia diária e memórias reconstruídas com origem identificável pelo diagnóstico. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Separação precedida de convivência.
- Discussão sem testemunha.
- Longo período sem crise.

## Critérios de aceite

- [ ] Cada dia de cada pessoa viva é recuperável com atividades e intervalos justificados.
- [ ] Consequências mentais seguem experiências anteriores e a projeção pessoal não recebe o futuro.

## Bloqueios e retomada

- **Sinal de bloqueio** — História preenche só marcos ou injeta justificativa retrospectiva.
- **Retomada** — Reconstruir a janela com eventos intermediários admissíveis. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
