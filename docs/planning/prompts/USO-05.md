# USO-05 — Verificar a mesma história nos três usos

Execute apenas USO-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — USO-04, USO-02, MUN-04
- **Branch** — `test/uso-05-verify-shared-history-across-consumers`
- **Título do PR** — `test(product): verify shared history across consumers`

## Objetivo

Verificar a mesma história nos três usos. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Use uma promessa, uma herança e uma mudança de regime como fio comum. Compare o NPC, a crônica e o explorador de mundo antes e depois de uma troca de foco. Preserve liberdade de voz sem mudar o ocorrido.

Compare no mesmo ramo a decisão de um NPC, a linha do tempo e uma crônica. A autorização muda quanto se vê. Os identificadores de fatos compartilhados continuam coerentes.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

Matriz de coerência entre consumidores e pacote de demonstração local. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Cronista conhece fato posterior.
- NPC conhece só rumor.
- Jogo abre um ramo alternativo.

## Critérios de aceite

- [ ] Todos apontam para os fatos autorizados do mesmo ramo.
- [ ] O surgimento da instituição antecede a classificação e a fala respeita o conhecimento local.

## Bloqueios e retomada

- **Sinal de bloqueio** — Duas superfícies discordam sobre um fato fixo.
- **Retomada** — Comparar o identificador, ramo, instante e projeção antes de autorizar entrega. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
