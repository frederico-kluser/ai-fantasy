# HIS-01 — Catalogar referências históricas utilizáveis

Execute apenas HIS-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — BASE-04
- **Branch** — `docs/his-01-inventory-historical-series-and-limitations`
- **Título do PR** — `docs(history): inventory historical series and limitations`

## Objetivo

Catalogar referências históricas utilizáveis. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique séries demográficas, econômicas, políticas e de tempo de trabalho por sociedade e época. Registre origem, cobertura, incerteza, direitos de uso e termos de redistribuição. Identifique populações omitidas.

Comece por inventário, população e trabalho. Catalogue versões, unidade de observação, omissões e restrições de cada fonte. Só use exemplos sintéticos até confirmar o direito de uso.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Catálogo de variáveis, licenças, definições e lacunas sem copiar microdados pessoais. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Ano sem censo.
- Limite geográfico alterado.
- Série restrita ou sub-representada.

## Critérios de aceite

- [ ] Cada variável tem procedência, unidade, denominador e uso permitido.
- [ ] Dados inadequados são excluídos com justificativa e alternativa.

## Bloqueios e retomada

- **Sinal de bloqueio** — Não há base para redistribuir ou interpretar uma série.
- **Retomada** — Usar apontador documental ou referência permitida. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
