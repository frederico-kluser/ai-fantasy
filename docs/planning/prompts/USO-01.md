# USO-01 — Publicar um contrato de integração independente da interface

Execute apenas USO-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — VIL-07
- **Branch** — `feat/uso-01-expose-a-versioned-simulation-boundary`
- **Título do PR** — `feat(api): expose a versioned simulation boundary`

## Objetivo

Publicar um contrato de integração independente da interface. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina criar, observar, avançar, propor uma ação tipada, restaurar e ramificar. Especifique relógio, limites, idempotência, erro e política de autoridade entre jogo hospedeiro e motor. Diferencie observador e participante.

Separe comandos com chave e revisão esperada das consultas paginadas por corte e perspectiva. Reenvios de um pagamento de 20 sobre dívida de 60 devem deixar saldo 40.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

API pública documentada com cliente mínimo sem DOM ou serviço de IA. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Repetir comando.
- Versão incompatível.
- Tentar impor fala como verdade por texto.

## Critérios de aceite

- [ ] Cliente puro reproduz o mesmo histórico que a vila de referência.
- [ ] Uma entrada inválida não altera o mundo e não atravessa permissões.

## Bloqueios e retomada

- **Sinal de bloqueio** — Cliente precisa alterar estado interno.
- **Retomada** — Reduzir a API e acrescentar intenção tipada validável. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
