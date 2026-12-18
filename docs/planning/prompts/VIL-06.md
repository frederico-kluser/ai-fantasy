# VIL-06 — Comparar vilas gêmeas com e sem inovação

Execute apenas VIL-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-05, BASE-04
- **Branch** — `test/vil-06-compare-paired-mill-adoption-scenarios`
- **Título do PR** — `test(village): compare paired mill adoption scenarios`

## Objetivo

Comparar vilas gêmeas com e sem inovação. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R10, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Copie o mesmo início. No ano 10 disponibilize somente a um ramo uma nova técnica de moagem. Use sementes pareadas e choques externos equivalentes. Analise adoção, preços, horas, moradia e concentração patrimonial.

Aplique E2. Para cada fundação, use um par com controle privado do moinho e outro com controle comum. Varie só a oferta da técnica dentro do par. Meça lazer semanal dos lares trabalhadores nos anos 11 a 15 e acompanhe composição e distribuição até o ano 50.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Relatório do moinho, pares reproduzíveis, distribuição dos efeitos e três trajetórias contrastantes. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Controle sem inovação.
- Técnica recusada.
- Repetição com moinho comunitário.
- Comparar apenas quem adotou com quem recusou, descartar vilas sem vendas ou romper o prefixo de um par antes da oferta.

## Critérios de aceite

- [ ] Antes da intervenção não há divergência causal.
- [ ] Cada conclusão separa acesso, adoção e impacto com incerteza e admite resultado nulo.
- [ ] A comparação principal é por oferta. O prefixo coincide dentro de cada par. Há incerteza por grupo e contraste entre regimes, com efeito nulo ou inconclusivo publicável.

## Bloqueios e retomada

- **Sinal de bloqueio** — Choques externos divergentes ou efeito roteirizado.
- **Retomada** — Restabelecer controle e repetir a comparação independente. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
