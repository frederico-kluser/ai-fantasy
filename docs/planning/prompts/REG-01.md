# REG-01 — Definir a contabilidade de uma região

Execute apenas REG-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — APR-04, VIL-04
- **Branch** — `feat/reg-01-reconcile-local-and-regional-balances`
- **Título do PR** — `feat(region): reconcile local and regional balances`

## Objetivo

Definir a contabilidade de uma região. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione localidades, unidades políticas e direitos sem exigir coordenadas. Modele residência, presença temporária, moeda, bens e obrigações intermunicipais. Defina o que é contado uma única vez.

Declare quem contabiliza o viajante e o bem em trânsito. Elimine transferências internas apenas do saldo consolidado, preservando os fluxos brutos por contraparte.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Esquema regional e consolidador por janela com invariantes de fronteira. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Trabalhador mora em outra cidade.
- Duas moedas locais.
- Município muda de jurisdição.

## Critérios de aceite

- [ ] Totais descontam transações internas e pessoas em trânsito têm localização contábil inequívoca.
- [ ] Mudança administrativa conserva identidade física e série comparável.

## Bloqueios e retomada

- **Sinal de bloqueio** — População duplicada ou dívida intrarregional computada duas vezes.
- **Retomada** — Reconciliar duas localidades antes de ampliar. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
