# USO-04 — Preparar um caderno de histórias de fantasia

Execute apenas USO-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — NAR-07, USO-03
- **Branch** — `feat/uso-04-export-linked-scenes-and-character-histories`
- **Título do PR** — `feat(web): export linked scenes and character histories`

## Objetivo

Preparar um caderno de histórias de fantasia. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Permita escolher período, núcleo familiar e perspectiva. Exporte cronologia, relações, capítulos e falas com fontes, hipóteses e licença do conteúdo fornecido. Permita edição autoral em cópia separada.

Anote cada trecho com sua fonte local, época e grau de certeza. A autoria pode alternar testemunhas e registrar versões discordantes sem alterar os acontecimentos.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

Caderno em Markdown e dados estruturados com índice de eventos e informações omitidas. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Duas biografias discordantes.
- Narrativa editada pelo autor.
- Gerar cronologia sem modelo.

## Critérios de aceite

- [ ] A exportação respeita a versão e a data de cada narrador.
- [ ] Editar texto não altera cronologia e a leitura estruturada funciona sem provedor.

## Bloqueios e retomada

- **Sinal de bloqueio** — Arquivo inclui informações fora da perspectiva ou material que não pode ser redistribuído.
- **Retomada** — Excluir campos e revalidar exportação. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
