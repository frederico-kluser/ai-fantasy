# APR-01 — Extrair pares entre estado inicial e resultado municipal

Execute apenas APR-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — VIL-07, HIS-05, RET-00
- **Branch** — `feat/apr-01-derive-multiscale-learning-examples`
- **Título do PR** — `feat(eval): derive multiscale learning examples`

## Objetivo

Extrair pares entre estado inicial e resultado municipal. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina janelas, episódios completos e resumos com estoques, fluxos, redes, choques e direitos. Diferencie histórico direto e reconstruído. Separe famílias de sementes, incluindo ramificações e derivados.

Use os contratos de âncora e os exemplos negativos de RET-00 ao definir o que cada janela retém. Preserve origens, obrigações, identidades expostas e distribuição conjunta de recursos e vínculos. Treine transições somente sobre histórias diretas independentes. Separe retornos para diagnóstico.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Conjunto de aprendizado versionado e ficha de procedência por janela. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Duas cópias do mesmo ramo.
- Fim de período incompleto.
- História reconstruída marcada como direta.
- Misturar um ramo reconstruído ao treino direto, perder um prazo de fronteira ou colocar irmãos de ramo em treino e reserva.

## Critérios de aceite

- [ ] Cada exemplo aponta à execução que o originou.
- [ ] Nenhum derivado da reserva aparece em treino e os históricos reconstruídos são identificáveis.
- [ ] A origem de cada janela é demonstrável. Nenhum derivado cruza partições. Cada restrição ligada à janela é recuperável.

## Bloqueios e retomada

- **Sinal de bloqueio** — Origem ausente ou mistura com o próprio modelo.
- **Retomada** — Isolar o lote e refazer o manifesto. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
