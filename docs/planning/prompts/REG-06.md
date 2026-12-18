# REG-06 — Comparar a região com municípios totalmente simulados

Execute apenas REG-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-05
- **Branch** — `test/reg-06-validate-aggregate-drift-and-coupling`
- **Título do PR** — `test(region): validate aggregate drift and coupling`

## Objetivo

Comparar a região com municípios totalmente simulados. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Construa região pequena toda detalhada e uma réplica com parte agregada. Use mesmos choques e várias durações. Compare margens, distribuições conjuntas, caudas, raridade e custo do modo reduzido.

Execute a etapa prospectiva de E4 sem entregar totais verdadeiros à previsão. Publique cobertura e custo de certificação. Reserve o parecer de economia total com retornos para RET-07.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Relatório de erro por horizonte, grupo e fronteira com limites de utilização. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Uma cidade isolada.
- Mercado altamente acoplado.
- Dez anos de migração líquida.

## Critérios de aceite

- [ ] Nenhuma perda contábil e domínio de validade publicado com incerteza.
- [ ] Falha em uma faixa impede promoção nessa faixa e identifica alternativa segura.

## Bloqueios e retomada

- **Sinal de bloqueio** — Deriva excede limite pré-registrado.
- **Retomada** — Encurtar janela ou usar granularidade validada e medir novamente. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
