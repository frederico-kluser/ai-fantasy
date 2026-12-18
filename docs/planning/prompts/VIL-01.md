# VIL-01 — Fundar uma população por parâmetros explícitos

Execute apenas VIL-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — LAR-07, VID-07
- **Branch** — `feat/vil-01-generate-consistent-founding-populations`
- **Título do PR** — `feat(village): generate consistent founding populations`

## Objetivo

Fundar uma população por parâmetros explícitos. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R04, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Gere pessoas, famílias, moradias, idades, ocupações e recursos a partir de parâmetros validados. Produza configurações de 100 e 300 habitantes iniciais. A população seguinte decorre de eventos.

Gere fundações independentes e preserve todos os descendentes de uma mesma condição inicial no mesmo bloco de avaliação. Registre pico e pessoa-dias efetivos.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Dois manifestos de fundação reproduzíveis e verificador de referências. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- 100 pessoas.
- 300 pessoas com nomes repetidos.
- Restrições incompatíveis de parentesco.

## Critérios de aceite

- [ ] A fundação fecha moradias, vínculos e contagens com a semente.
- [ ] Cenário inviável fornece motivo sem ajustar números em silêncio.

## Bloqueios e retomada

- **Sinal de bloqueio** — Laço órfão ou truncamento para oito.
- **Retomada** — Separar o elenco de encontro da população. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
