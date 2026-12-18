# VIL-03 — Medir o piloto de um ano e congelar orçamento

Execute apenas VIL-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-02, BASE-03, ECO-05
- **Branch** — `perf/vil-03-profile-a-year-of-autonomous-households`
- **Título do PR** — `perf(village): profile a year of autonomous households`

## Objetivo

Medir o piloto de um ano e congelar orçamento. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R04, R05, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Execute cenários de baixa e alta atividade. Decomponha custo de calendário, percepção, decisão, memória, arquivo, retomada e navegador. Fixe metas e ambiente antes da validação de 50 anos.

Meça 100, 200 e 300 moradores iniciais em baixa e alta atividade. Alterne as variantes, registre tempos frios e quentes, custo de cada mecanismo, tamanho do arquivo, estado inicial e exposição efetiva. Compare com os perfis de R16 e guarde o motivo de cada corte.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Relatório do piloto com distribuição, metas versionadas e conjunto reservado. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- 100 e 300 habitantes.
- Dia de crise.
- Ramo restaurado no sexto mês.
- Tentar ajustar a meta com os resultados confirmatórios ou projetar 50 anos a partir de uma cena de oito pessoas.

## Critérios de aceite

- [ ] Medições discriminam custo real por ano e por evento com e sem diagnóstico.
- [ ] Orçamento para tempo, memória, disco e retomada registrado antes da reserva.
- [ ] Perfis registrados antes de abrir a reserva, com picos, falhas e limites publicados. O piloto não entra no teste confirmatório.

## Bloqueios e retomada

- **Sinal de bloqueio** — Amostra mistura aquecimento, renderização e motor.
- **Retomada** — Separar etapas, reter resultados antigos e repetir. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
