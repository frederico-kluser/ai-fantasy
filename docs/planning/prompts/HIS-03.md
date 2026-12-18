# HIS-03 — Construir réplicas e controles históricos

Execute apenas HIS-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — HIS-02, VIL-04
- **Branch** — `test/his-03-construct-paired-historical-benchmarks`
- **Título do PR** — `test(history): construct paired historical benchmarks`

## Objetivo

Construir réplicas e controles históricos. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare mecanismos de preços, estrutura familiar, saúde, trabalho, distribuição de riqueza e mobilidade em condições iniciais documentadas. Prepare controles simples, cenários sem mudança e limites físicos.

Aplique à simulação o mesmo recorte que gerou a estatística. Vínculos de trabalho formal, pessoas empregadas e horas de cuidado pedem observações distintas.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Conjunto de pares com ficha por período, hipótese e observável. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Mesma riqueza com propriedade diferente.
- Choque ausente.
- Desigualdade com dados censurados.

## Critérios de aceite

- [ ] Cada indicador corresponde a definição observável e unidade comum.
- [ ] Intervenções e desfechos reservados não entram nas regras de geração.

## Bloqueios e retomada

- **Sinal de bloqueio** — Cenário exige reproduzir o próprio gabarito como entrada.
- **Retomada** — Separar condição inicial de consequência. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
