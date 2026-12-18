# VIL-02 — Indexar relações e compromissos ativos

Execute apenas VIL-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-01, PSI-01
- **Branch** — `perf/vil-02-index-active-contacts-and-scheduled-work`
- **Título do PR** — `perf(village): index active contacts and scheduled work`

## Objetivo

Indexar relações e compromissos ativos. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R01, R04, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Evite materializar relações entre todos os pares. Use índices por local, família, notícia e vencimento. Preserve os habitantes isolados e compare com uma busca integral em conjuntos pequenos.

Compare listas canônicas indexadas e varredura integral em dia tranquilo, feira, contatos densos e cancelamentos. Confira alternativas descartadas e pesos antes da escolha.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Índices reconstruíveis e evidência de paridade com referência simples. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Morador sem contatos.
- Feira com dezenas de presentes.
- Contato recuperado após vinte anos.

## Critérios de aceite

- [ ] Mesmas decisões, empates e hashes da busca de referência.
- [ ] O índice mede custo por contato relevante e inclui prazos fora da vizinhança.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um contato distante desaparece ou o índice muda empates.
- **Retomada** — Retornar à busca simples até isolar a diferença. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
