# PES-01 — Revisar a pesquisa e mapear mudanças no plano

Execute apenas PES-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — Nenhuma
- **Branch** — `docs/pes-01-map-independent-findings-to-roadmap-tasks`
- **Título do PR** — `docs(research): map independent findings to roadmap tasks`

## Objetivo

Revisar a pesquisa e mapear mudanças no plano. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Use docs/planning/deep-research.md com o índice do DAG. Se houver relatório externo, confira-o nas fontes. Caso contrário, investigue as perguntas priorizadas. Classifique cada resposta por qualidade da evidência e vincule cada proposta de alteração aos consumidores afetados.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Matriz de evidências, hipóteses refutáveis e proposta de mudanças por ID em docs/planning/research-findings.md. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Fórmula só descrita em wiki.
- Fonte contradiz relato de desenvolvedor.
- Tarefa afetada já tem consumidores.

## Critérios de aceite

- [ ] Cada recomendação tem origem, confiança, alternativa barata e teste que pode refutá-la.
- [ ] Mudanças sugeridas em dependências preservam DAG e decisões do maintainer.

## Bloqueios e retomada

- **Sinal de bloqueio** — Mudança sustentada apenas por fonte não verificável.
- **Retomada** — Isolar a recomendação, explicitar a lacuna e manter a hipótese anterior como provisória. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
