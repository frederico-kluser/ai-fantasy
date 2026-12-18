# VIL-05 — Validar cinquenta anos nos dois tamanhos de vila

Execute apenas VIL-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-04, OBSERV-02, OBSERV-03
- **Branch** — `test/vil-05-validate-fifty-years-at-both-population-bounds`
- **Título do PR** — `test(village): validate fifty years at both population bounds`

## Objetivo

Validar cinquenta anos nos dois tamanhos de vila. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R04, R05, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique o protocolo congelado a cenários iniciais de 100 e 300 habitantes. Compare continuidade, pontos de restauração, diagnóstico e o custo da primeira e última década. Identifique saídas naturais e cortes técnicos.

Cruze 100 e 300 iniciais com gravação, retomada, diagnóstico frequente, ausência do leitor e falha de um leitor falso. Separe mudanças demográficas espontâneas de cortes de capacidade. O adaptador de NAR-07 entra somente na revalidação posterior.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Matriz de desempenho e invariantes com recibos de execução e reprodução. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Retomar nos anos 10 e 49.
- Campanha sem narrativa.
- Expansão além da população inicial.
- Abrir o inspetor no fim de uma década, desligá-lo e comparar a agenda do primeiro ano seguinte.

## Critérios de aceite

- [ ] As execuções de referência chegam ao ano 50 com balanços fechados e hashes reproduzidos.
- [ ] Recursos cabem nas metas publicadas e restrições demográficas são relatadas.
- [ ] Ambos os tamanhos completam 50 anos no orçamento congelado, com zero divergência entre condições de leitura e todas as interrupções incluídas no relatório.

## Bloqueios e retomada

- **Sinal de bloqueio** — Queda, corte tratado como conclusão ou meta excedida.
- **Retomada** — Localizar primeiro ano problemático e repetir após correção. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
