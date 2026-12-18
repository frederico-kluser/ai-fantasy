# VID-01 — Representar infância, maturidade e envelhecimento

Execute apenas VID-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — LAR-01
- **Branch** — `feat/vid-01-track-age-and-life-stages`
- **Título do PR** — `feat(life): track age and life stages`

## Objetivo

Representar infância, maturidade e envelhecimento. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Associe nascimento, idade e capacidades funcionais à evolução do morador. Preserve o rótulo estético das campanhas históricas. Defina dependência de cuidados e mudanças graduais por idade.

Mantenha instante de nascimento e incerteza de origem no novo estado. Faixa de apresentação legada não fornece uma data individual retroativa.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Modelo de estágios e eventos do calendário de vida. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Aniversário durante encontro.
- Reabrir após mudança de etapa.
- Fundador sem data detalhada.

## Critérios de aceite

- [ ] Cada transição ocorre uma vez e o valor usado nas decisões está no estado.
- [ ] Datas aproximadas são reproduzíveis e identificadas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Rótulo visual altera o comportamento ou a data regride.
- **Retomada** — Separar idade efetiva e apresentação. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
