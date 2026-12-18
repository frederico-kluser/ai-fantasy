# REG-05 — Delegar decisões a instituições regionais

Execute apenas REG-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-04, POD-03
- **Branch** — `feat/reg-05-model-public-actions-across-towns`
- **Título do PR** — `feat(region): model public actions across towns`

## Objetivo

Delegar decisões a instituições regionais. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue tributos, serviços, recursos, autoridade e decisões de construção de novas localidades. Distribua custos entre participantes e permita fracasso, dissenso ou abandono. Registre quem recebeu notícias dessas ações.

Antes de comprometer tributos ou obras, concilie trabalho, direitos, meios de execução e prazos de cada localidade. Uma autoridade declarada pode falhar na execução.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Calendário institucional e caso de fundação ou dissolução de um assentamento. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Nova vila sem excedente.
- Cobrança contestada.
- Trabalho transferido entre cidades.

## Critérios de aceite

- [ ] Criação redistribui pessoas e recursos com origem identificada.
- [ ] Decisões públicas exigem meios e alteram localidades sem duplicar trabalho.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resultado macro impõe ação individual incompatível com fatos fixos.
- **Retomada** — Restringir a transição e preservar o compromisso. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
