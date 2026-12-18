# PES-01 — Revisar a pesquisa e mapear mudanças no plano

Execute apenas PES-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — Nenhuma
- **Branch** — `docs/pes-01-map-independent-findings-to-roadmap-tasks`
- **Título do PR** — `docs(research): map independent findings to roadmap tasks`

## Objetivo

Revisar a pesquisa e mapear mudanças no plano. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R01, R02, R03, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

O relatório recebido e as decisões de planejamento já estão registrados. Faça a auditoria independente das referências que sustentam mudanças de alto custo. Compare docs/planning/deep-research.md com as alegações e os limites publicados. Registre versões, contradições, lacunas e propostas por ID.

Parta da síntese incorporada. Para cada decisão de alto custo, confira o trecho original, a versão, o direito de uso e a independência das referências. Mantenha separadas afirmações documentais, testes em miniatura, inferências, hipóteses e lacunas. Devolva as correções por tarefa e por sucessor.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Revisão datada da matriz de docs/planning/research-findings.md, com resultados de conferência, hipóteses refutáveis e eventuais correções de dependências. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Fórmula só descrita em wiki.
- Fonte contradiz relato de desenvolvedor.
- Tarefa afetada já tem consumidores.
- Usar o protótipo de 1997 como prova da implementação comercial ou a página de uma comunidade como fonte única da reconstrução.

## Critérios de aceite

- [ ] Cada recomendação tem origem, confiança, alternativa barata e teste que pode refutá-la.
- [ ] Mudanças sugeridas em dependências preservam DAG e decisões do maintainer.
- [ ] Cada proposta identifica a evidência delimitada, o rival mais simples, a condição de abandono e a ação se a fonte ficar indisponível.

## Bloqueios e retomada

- **Sinal de bloqueio** — Mudança sustentada apenas por fonte não verificável.
- **Retomada** — Isolar a recomendação, explicitar a lacuna e manter a hipótese anterior como provisória. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
