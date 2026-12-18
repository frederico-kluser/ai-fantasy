# HIS-05 — Validar plausibilidade fora da calibração

Execute apenas HIS-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — HIS-04
- **Branch** — `test/his-05-evaluate-unseen-eras-and-societies`
- **Título do PR** — `test(history): evaluate unseen eras and societies`

## Objetivo

Validar plausibilidade fora da calibração. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R11, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique o perfil congelado à reserva histórica. Compare distribuições, durações, taxas condicionais e dependência entre séries. Registre eventos plausíveis mas raros e exemplos em que a hipótese falha.

Compare previsões da vila após aplicar a máscara documental do conjunto municipal. Liste os mecanismos já implementados e os padrões que permanecem indistinguíveis. Conserve lacrados os blocos nacionais e mundiais.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Parecer por mecanismo, cobertura, limites de generalização e plano de reversão. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Período inédito.
- Sociedade com costume alternativo.
- Série curta com alta incerteza.
- Usar ajuste de jornadas ou renda municipal para validar coerção ou guerra ainda ausentes.

## Critérios de aceite

- [ ] Parecer informa desempenho e incerteza contra a referência sem exigir datas idênticas.
- [ ] Uma hipótese negativa ou inconclusiva não vira parâmetro promovido.
- [ ] Cada afirmação tem mecanismo implementado e reserva de vila correspondente. Os demais resultados ficam expressamente em aberto.

## Bloqueios e retomada

- **Sinal de bloqueio** — Reutilização da reserva para sustentar nova promoção após ajuste.
- **Retomada** — Classificar como desenvolvimento e obter reserva independente. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
