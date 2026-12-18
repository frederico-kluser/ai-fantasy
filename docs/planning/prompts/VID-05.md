# VID-05 — Acompanhar fertilidade, gestação, nascimento e cuidado

Execute apenas VID-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-03, VID-04, LAR-05
- **Branch** — `feat/vid-05-schedule-births-and-dependent-care`
- **Título do PR** — `feat(life): schedule births and dependent care`

## Objetivo

Acompanhar fertilidade, gestação, nascimento e cuidado. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Use parâmetros abstratos por estágio e contexto. Registre início, curso, desfecho e demandas de cuidado. Atribua identidade, responsáveis e lar à criança sem depender de um único arranjo familiar.

Transfira o caso em curso junto da pessoa. Um corte antes e outro depois do nascimento devem produzir uma única identidade por recém-nascido.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Eventos de nascimento e responsabilidades de cuidado com estados incompletos explícitos. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mudança durante a gestação.
- Perda de responsável.
- Retomada no instante do nascimento.

## Critérios de aceite

- [ ] Um nascimento produz uma identidade e um incremento populacional.
- [ ] Toda dependência de cuidado tem responsável ou falta visível.

## Bloqueios e retomada

- **Sinal de bloqueio** — Duplicação de criança ou vínculo com pessoa inexistente.
- **Retomada** — Revalidar o evento antes da consolidação. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
