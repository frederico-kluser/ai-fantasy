# VID-07 — Conferir balanço demográfico de uma família

Execute apenas VID-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-05, VID-06, LAR-07
- **Branch** — `test/vid-07-reconcile-a-multigenerational-household`
- **Título do PR** — `test(life): reconcile a multigenerational household`

## Objetivo

Conferir balanço demográfico de uma família. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Acompanhe dez anos de uma família e inclua controles dirigidos de nascimento, incapacidade e morte. Separe eventos forçados para verificação dos observados livremente. Confira o estado antes da sucessão.

Use tempo em risco, exposições e mudanças de elegibilidade. Compare a sobrevivência sob causas concorrentes no ano inteiro e em partições. Registre entradas e saídas brutas por viagem e cuidado transferido. Para duas vilas, reconcilie o caso 8 + 5 de R09 inclusive depois do nascimento, mudança e óbito.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Livro demográfico por ano e caso de retomada entre gerações. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Família sem filhos.
- Casa com três gerações.
- Reabertura após perda de cuidador.
- Particionar o ano em 1, 2, 12 e 365 partes, cruzar uma fronteira e incluir indevidamente tempo já sem exposição.

## Critérios de aceite

- [ ] População final fecha por origem e saída a cada ano.
- [ ] Pendências familiares sobrevivem ao replay e toda ação tem autor vivo no instante.
- [ ] Mesma massa de referência antes da quantização, erro inteiro limitado e declarado. Nenhum viajante duplicado. População final regional 13 no caso de duas vilas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um caso dirigido é apresentado como frequência natural.
- **Retomada** — Separar os relatórios e repetir o controle. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
