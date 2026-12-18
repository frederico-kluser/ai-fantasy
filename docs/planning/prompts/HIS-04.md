# HIS-04 — Calibrar parâmetros e medir sensibilidade

Execute apenas HIS-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — HIS-03, VIL-06
- **Branch** — `feat/his-04-estimate-sensitivity-across-historical-ensembles`
- **Título do PR** — `feat(eval): estimate sensitivity across historical ensembles`

## Objetivo

Calibrar parâmetros e medir sensibilidade. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Priorize parâmetros por sensibilidade, teste interações e retire mecanismos isoladamente. Compare várias sementes e regiões. Registre conjuntos alternativos que explicam os mesmos dados e reserve hipóteses não identificáveis.

Compare controle constante e perda por distância à faixa documental. Conserve perfis indistinguíveis, teste sensibilidade dos pesos e documente a parcela do erro causada pela falta de cobertura.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Relatório de ajuste com intervalos, versões de parâmetros e comparação contra referência simples. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dois parâmetros compensatórios.
- Resultado raro.
- Política que melhora renda e piora sobrevida simulada.

## Critérios de aceite

- [ ] Protocolo fixa métricas antes da avaliação externa e informa perdas por grupo.
- [ ] Perfis alternativos e custo ficam visíveis sem selecionar só o melhor caso.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ajuste consulta reserva ou disfarça erro num subgrupo.
- **Retomada** — Invalidar seleção e separar novo conjunto. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
