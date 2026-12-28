# OBSERV-03 — Comparar indicadores coletivos com histórias individuais

## Retomada do protótipo arquivado

**O que já foi feito.** A comparação entre duas vilas inclui sete cortes públicos, a leitura das distribuições, histórias familiares e uma alternativa textual. A [cópia recuperada](<../legacy/observ-03.patch>) e a [base para reprodução](<../legacy/README.md>) preservam o trabalho de dezembro.

**O que falta.** Reconstruir os totais pelos lançamentos, preservar as lacunas e verificar a privacidade da projeção. Reaproveitar os casos de dados. O painel web permanece arquivado. O próximo uso está em [VDA-02](<VDA-02.md>). As instruções abaixo documentam a tarefa histórica.

Execute apenas OBSERV-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — OBSERV-01, VIL-03
- **Branch** — `feat/observ-03-compare-village-distributions-and-timelines`
- **Título do PR** — `feat(web): compare village distributions and timelines`

## Objetivo

Comparar indicadores coletivos com histórias individuais. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Mostre população, renda, riqueza, preços, trabalho, lazer e moradia com denominadores, lacunas e filtros temporais. Permita investigar famílias participantes de um agregado. Exporte um resumo sem dados privados.

Exiba população em risco, unidade, censura e intervalo de incerteza. Ofereça a tabela acessível e a cadeia de causas de um caso selecionado.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Painel de comparação acessível e exportação versionada de séries. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mercado sem vendas.
- Duas vilas com tamanhos distintos.
- Filtro de ano sem registros.

## Critérios de aceite

- [ ] Ausência de dado é distinta de zero.
- [ ] Uma seleção reproduz o total pelos lançamentos e a alternativa textual contém as mesmas medidas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Gráfico esconde denominador ou exporta pensamentos.
- **Retomada** — Bloquear o campo e revisar a projeção. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
