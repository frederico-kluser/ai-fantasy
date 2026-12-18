# REG-04 — Conciliar comércio, migração e notícias entre cidades

Execute apenas REG-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-03, ECO-08
- **Branch** — `feat/reg-04-record-cross-town-flows-and-evidence`
- **Título do PR** — `feat(region): record cross-town flows and evidence`

## Objetivo

Conciliar comércio, migração e notícias entre cidades. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R10, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Consolide expedição, trânsito e recebimento por um mesmo identificador. Preserve cidadãos que passaram ao foco, bens únicos e compromissos externos. Separe notícia falsa de fato real e de soma regional.

Conecte Vale e Porto pelo diário de fronteira. Uma viagem liga saída, trânsito e chegada de B. A transferência de F7 tem um só título e um recibo conjunto. Uma mensagem tem tempos distintos de envio e recebimento. Revalide a continuação das duas cidades a cada compromisso.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Diário de fronteira com correlação de eventos e projeções por observador. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Migrante chega antes da notícia.
- Venda de bem único à distância.
- Mercadoria perdida em trânsito.
- Permitir a E revender F7 sem readquirir o título ou registrar B nas duas cidades durante a viagem.

## Critérios de aceite

- [ ] Cada fluxo tem origem, destino, tempo e saldo conciliados.
- [ ] Somente fatos cruzados que exigem identidade são fixados sem inventar a biografia ausente.
- [ ] Cada viagem e cada transferência gera um par conciliado de efeitos. Não há presença incompatível, entrega antecipada ou segundo título.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um registro de notícia cria o acontecimento noticiado.
- **Retomada** — Separar fato da declaração e repetir o percurso. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
