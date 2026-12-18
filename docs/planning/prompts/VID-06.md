# VID-06 — Encerrar a vida e cancelar compromissos futuros

Execute apenas VID-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-03, VID-04, LAR-05
- **Branch** — `feat/vid-06-reconcile-death-with-pending-obligations`
- **Título do PR** — `feat(life): reconcile death with pending obligations`

## Objetivo

Encerrar a vida e cancelar compromissos futuros. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina riscos condicionais por estado e intervalo. Consolide o instante da morte uma vez, encerre ações, mantenha memórias de terceiros e encaminhe bens e dependentes a pendências identificadas.

Encerre a exposição ao risco e as ofertas futuras na data do óbito. Conserve vínculos passados e identifique o responsável por obrigações pendentes.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Evento terminal, lista de pendências e sinalização de notícia por fonte. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Morte antes de salário.
- Duas causas simultâneas.
- Parente distante ainda sem notícia.

## Critérios de aceite

- [ ] Não há ato novo do falecido após a morte.
- [ ] Patrimônio e dependentes continuam rastreáveis e a informação se difunde com atraso.

## Bloqueios e retomada

- **Sinal de bloqueio** — Agendamento póstumo ou desaparecimento de dívida.
- **Retomada** — Localizar a primeira pendência sem tratamento. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
