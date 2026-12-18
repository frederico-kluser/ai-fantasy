# APR-03 — Comparar regras, tabelas e modelos aprendidos

Execute apenas APR-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — APR-02, PES-01
- **Branch** — `test/apr-03-compare-analytical-and-learned-surrogates`
- **Título do PR** — `test(scales): compare analytical and learned surrogates`

## Objetivo

Comparar regras, tabelas e modelos aprendidos. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare a referência com alternativas justificadas pela pesquisa, inclusive perceptron multicamadas se houver evidência e dados. Avalie erros conjuntos, caudas, velocidade, memória e deriva em horizontes compostos. Admita manter a regra simples.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Experimento reprodutível, ficha do candidato e decisão por domínio. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Mesmos dados para todos os candidatos.
- Choque raro na reserva.
- Queda de precisão ao repetir janelas.

## Critérios de aceite

- [ ] O vencedor respeita restrições duras e orçamento medido.
- [ ] Relatório explica ganhos frente à referência ou recomenda conservá-la.

## Bloqueios e retomada

- **Sinal de bloqueio** — Promoção de candidato com dados insuficientes, custo excessivo ou sem ganho.
- **Retomada** — Documentar o resultado e conservar a referência simples, que também permite encerrar o estudo. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
