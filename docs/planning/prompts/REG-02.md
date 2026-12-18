# REG-02 — Reduzir uma cidade ao sair do foco

Execute apenas REG-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-01
- **Branch** — `feat/reg-02-snapshot-an-unfocused-locality`
- **Título do PR** — `feat(region): snapshot an unfocused locality`

## Objetivo

Reduzir uma cidade ao sair do foco. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R02, R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Feche o calendário até a data de saída. Grave estado detalhado recuperável, distribuições condicionais, elegibilidade inicial, acordos e fatos conhecidos externamente. Reserve pendências que cruzam a data.

Ao mudar o foco, feche apenas instantes completos. Persista o estado de saída, versão civil, direitos em vigor, compromissos, sorteios já fixados, escolhas ainda livres e diário de fatos entre cidades. Ler uma ficha não constitui mudança de foco.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Pacote de saída versionado e resumo verificável por recomposição imediata. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Trocar foco no vencimento.
- Sair durante uma gestação.
- Cidade sem habitantes.
- Comprometer o mesmo bem em dois acordos durante a mesma janela e consultar uma biografia ainda aberta.

## Critérios de aceite

- [ ] Resumo confere com o arquivo detalhado e a saída não sorteia biografias futuras.
- [ ] Pendências continuam identificáveis fora do foco.
- [ ] A saída é reversível, detecta obrigações incompatíveis e mantém livre o interior não determinado. Uma consulta passiva não escolhe uma vida.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resumo perde direito individual conhecido.
- **Retomada** — Adicionar o vínculo necessário e repetir redução sem avanço. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
