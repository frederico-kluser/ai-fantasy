# USO-02 — Integrar um NPC em um cenário original

Execute apenas USO-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — USO-01, NAR-07
- **Branch** — `feat/uso-02-demonstrate-persistent-nonplayer-character-memory`
- **Título do PR** — `feat(api): demonstrate persistent nonplayer character memory`

## Objetivo

Integrar um NPC em um cenário original. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Monte uma pequena interação em que um jogo hospedeiro consulta um NPC, propõe uma ação e volta após dias. Ofereça texto pronto ou narração opcional a partir do mesmo ato. Documente o caminho de integração para mods.

Teste o NPC sem rede, com comando duplicado e com oferta que deixou de existir. O cliente externo só recebe os fatos acessíveis e as consequências confirmadas.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

Exemplo executável e guia de integração com log e retomada. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Jogo sem conexão.
- Retorno após promessa.
- Cliente tenta consultar o pensamento de outro NPC.

## Critérios de aceite

- [ ] O NPC conserva apenas o conhecimento obtido e o acordo reaparece.
- [ ] Trocar encenação deixa a mesma consequência no jogo e no arquivo.

## Bloqueios e retomada

- **Sinal de bloqueio** — O hospedeiro e o motor aplicam duas vezes o mesmo ato.
- **Retomada** — Consolidar em uma autoridade e deduplicar. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
