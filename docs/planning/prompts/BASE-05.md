# BASE-05 — Isolar o núcleo de toda inferência narrativa

Execute apenas BASE-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — BASE-02
- **Branch** — `test/base-05-enforce-simulation-independence-from-narration`
- **Título do PR** — `test(engine): enforce simulation independence from narration`

## Objetivo

Isolar o núcleo de toda inferência narrativa. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Mapeie todas as importações e entradas de campanha. Impeça que o novo ciclo consuma a porta de IA, a prosa ou o cache. Preserve a entrada textual do ambiente histórico sob seu contrato anterior.

Use um adaptador que acusa qualquer chamada e um observador passivo que consulta em toda oportunidade. Exercite as portas que existem nesta etapa. Defina a mesma comparação para a saída e a volta, a ser repetida com a campanha em VIL-05 e a reconstrução em RET-05, sem depender delas agora.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

Teste de fronteira em scripts/ e caso de controle com adaptador que falha se consultado. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Rodar sem chave.
- Alternar narrador falso durante replay.
- Tentar aplicar legenda como ação.
- Tentar impor chave de provedor ao avanço ou à reexecução e trocar a frequência de inspeção.

## Critérios de aceite

- [ ] Zero chamadas de modelo em criação programada, evolução e reprodução da vila.
- [ ] O modo histórico ainda aceita suas gravações e o teste detecta uma dependência proibida.
- [ ] Nenhuma chamada na escrita. Agendas lógicas, hashes e próximos sorteios permanecem iguais com o leitor ausente, ativo ou em falha.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma resposta textual alcança o estado.
- **Retomada** — Interromper na fronteira e reproduzir o fluxo mínimo. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
