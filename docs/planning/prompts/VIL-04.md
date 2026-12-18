# VIL-04 — Integrar crescimento, migração e ciclos coletivos

Execute apenas VIL-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-03, ECO-09, POD-02, TEC-02
- **Branch** — `feat/vil-04-integrate-migration-and-generational-change`
- **Título do PR** — `feat(village): integrate migration and generational change`

## Objetivo

Integrar crescimento, migração e ciclos coletivos. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R04, R09, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Resolva entrada, saída, visitas longas e retorno entre vila e exterior delimitado. Integre sucessão, reprodução, emprego, inovação e vida familiar. Use fluxos explícitos para o exterior inicial.

Reconcilie entradas e saídas brutas mesmo quando o saldo for zero. Uma extinção natural e um encerramento por limite de recursos são resultados distintos.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Cenário completo de dez anos com domicílios e balanços anuais. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Família inteira muda de lugar.
- Saída de pessoa endividada.
- Vila perde todos os moradores.

## Critérios de aceite

- [ ] Nascimentos, óbitos, entradas e saídas explicam cada variação populacional.
- [ ] Direitos e dívidas sobrevivem à mudança e o vazio tem desfecho definido.

## Bloqueios e retomada

- **Sinal de bloqueio** — Migração gera uma segunda pessoa ou apaga obrigações.
- **Retomada** — Conferir livro de fronteira e identidade global. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
