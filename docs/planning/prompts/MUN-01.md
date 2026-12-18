# MUN-01 — Derivar transições planetárias de histórias regionais

Execute apenas MUN-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P15 · Mundo populacional e foco móvel
- **Dependências diretas** — PAI-05, APR-05
- **Branch** — `feat/mun-01-derive-world-profiles-from-regional-trajectories`
- **Título do PR** — `feat(world): derive world profiles from regional trajectories`

## Objetivo

Derivar transições planetárias de histórias regionais. Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele coortes populacionais, produção, recursos, difusão técnica e regimes de incerteza com dados de países certificados. Compare perfis explícitos e aprendidos com horizontes encadeados. Separe erro regional de erro mundial.

Aprenda apenas com regiões já comparadas ao detalhe. Transporte o erro medido na escala anterior e retenha uma região e uma época inteiras para a nova avaliação.

Mantenha o orçamento e a validade do treino separados das alegações de coerência histórica.

## Entregáveis

Perfil mundial versionado, domínio, referência simples e avaliação de deriva. Área prevista — packages/engine/src/, eval/scales/world/ e apps/web/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- País ausente do treino.
- Queda demográfica rara.
- Choques correlacionados em regiões vizinhas.

## Critérios de aceite

- [ ] Procedência remonta aos países e às vilas de origem.
- [ ] Erros propagados e regiões fora da cobertura são declarados antes da promoção.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um ajuste mundial mascara erro regional relevante.
- **Retomada** — Corrigir a camada de origem e reconstruir a amostra. Repita o caso afetado e anexe a evidência.

## Cuidados

Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
