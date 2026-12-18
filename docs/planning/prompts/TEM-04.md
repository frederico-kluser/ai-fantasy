# TEM-04 — Resolver disputas no mesmo instante

Execute apenas TEM-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-02, TEM-03
- **Branch** — `feat/tem-04-resolve-competing-event-claims-atomically`
- **Título do PR** — `feat(engine): resolve competing event claims atomically`

## Objetivo

Resolver disputas no mesmo instante. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R01, R04, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe intenção, verificação de pré-condições e aplicação indivisível. Revalide a segunda ação quando a primeira consome um recurso. Relacione cada efeito às suas causas anteriores.

Libere intervalos encerrados, aplique choques, liquide contratos válidos e só então apure mora. Congele a leitura, receba intenções e arbitre componentes de pedidos que compartilham vagas ou saldo. Use direito, urgência, prazo, espera e sorteio nomeado entre iguais. Revalide o pedido inteiro e reserve cada uso em intervalo fechado no início e aberto no fim.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Redutor de transações, identificador idempotente e registro causal. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Duas reservas do último quarto.
- Reapresentar uma compra.
- Falha no último efeito da transação.
- Inverter a entrada de duas famílias que querem a mesma vaga e injetar falha no último lançamento de uma operação com duas contrapartes.

## Critérios de aceite

- [ ] Cada recurso exclusivo tem no máximo um novo titular por operação válida.
- [ ] Falha mantém o estado anterior e informa o conflito sem consumir efeitos duplicados.
- [ ] A mesma vaga tem um só ocupante. A permutação preserva resultados e uma falha não deixa reserva, saldo, evento ou sorteio parcial.

## Bloqueios e retomada

- **Sinal de bloqueio** — Saldo negativo ou referência causal futura.
- **Retomada** — Rejeitar o lote e localizar o efeito inicial. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
