# NAR-07 — Provar que a história independe da narração

Execute apenas NAR-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-06, VIL-05
- **Branch** — `test/nar-07-prove-story-requests-preserve-world-history`
- **Título do PR** — `test(narrative): prove story requests preserve world history`

## Objetivo

Provar que a história independe da narração. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare campanhas idênticas com nenhuma leitura, leitura frequente, erro e troca de modelo falso. Revise cegamente as falas NPC separadas das entradas humanas e a coerência de relatos contraditórios.

Repita BASE-05 e VIL-05 com leitor desligado, resposta parcial, recusa, atraso, cache quente, texto hostil, troca de narrador e exportação. Compare em cada marco agenda, decisões, saldos, direitos e próxima chave. Meça compreensão em leitura cega independente.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Matriz de não interferência e rubrica de leitura humana em docs/evaluation/. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Modelo devolve instrução indevida.
- Repetir em dois ramos.
- Classificar após o fim da campanha.
- Deixar uma recusa consumir o próximo sorteio ou reconhecer uma frase convincente como prova de um fato.

## Critérios de aceite

- [ ] Mesmos hashes, agendas e próximos sorteios em todos os modos.
- [ ] Zero divulgação indevida nos controles e resultado humano separado de validação automática.
- [ ] Os modos preservam hashes, agendas e próximos sorteios. A avaliação humana informa fidelidade e naturalidade separadas da aceitação técnica.

## Bloqueios e retomada

- **Sinal de bloqueio** — Diferença no mundo ou vazamento.
- **Retomada** — Desativar narrativa afetada e comparar primeiro evento divergente. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
