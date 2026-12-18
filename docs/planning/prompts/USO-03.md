# USO-03 — Configurar regras de fantasia por dados

Execute apenas USO-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — USO-01, TEC-02
- **Branch** — `feat/uso-03-define-validated-fantasy-scenario-rules`
- **Título do PR** — `feat(world): define validated fantasy scenario rules`

## Objetivo

Configurar regras de fantasia por dados. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R03, R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente um pacote declarativo com requisitos, custos, capacidades, transmissão e limites. Use magia de produção de alimento como exemplo original. Registre fontes explícitas e consequências sem dispor de texto executável.

Use regras declarativas com unidades, versão e limites. Um nome de fantasia pode mudar a apresentação sem introduzir comportamento ou privilégio oculto.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

Esquema de cenário, exemplo de acesso amplo e exemplo de acesso restrito. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Produção com limite.
- Poder restrito a grupo.
- Regra inválida que referencia recurso ausente.

## Critérios de aceite

- [ ] Trocar nome ou prosa deixa os resultados idênticos.
- [ ] Alterar acesso muda oportunidades por regra auditável sem obrigar consequência política.

## Bloqueios e retomada

- **Sinal de bloqueio** — Descrição literária aciona efeito sem parâmetro ou pacote executa código arbitrário.
- **Retomada** — Recusar o conteúdo e informar a regra incompatível. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
