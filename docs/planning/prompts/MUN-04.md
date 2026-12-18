# MUN-04 — Navegar do planeta à vida de uma pessoa

Execute apenas MUN-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P15 · Mundo populacional e foco móvel
- **Dependências diretas** — MUN-03, OBSERV-03
- **Branch** — `feat/mun-04-explore-linked-population-and-personal-histories`
- **Título do PR** — `feat(web): explore linked population and personal histories`

## Objetivo

Navegar do planeta à vida de uma pessoa. Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Apresente população, período, procedência e incerteza de cada escala. Separe consultar um agregado e pedir reconstrução. Dê progresso, custo estimado quando disponível e cancelamento seguro.

Diferencie navegação passiva, nova solicitação de foco e retorno confirmado. Uma região sem prova de continuação mantém a última versão íntegra e uma indicação de pendência.

Mantenha o orçamento e a validade do treino separados das alegações de coerência histórica.

## Entregáveis

Navegação hierárquica sem mapa obrigatório e histórico de troca de foco. Área prevista — packages/engine/src/, eval/scales/world/ e apps/web/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Inspecionar sem trocar.
- Entrar numa cidade recém-formada.
- Cancelar retorno longo.

## Critérios de aceite

- [ ] Leitura simples não materializa moradores.
- [ ] Toda mudança de foco confirma data, origem e estado recuperável antes de abrir detalhes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Interface apresenta estimativa como fato biográfico.
- **Retomada** — Identificar o tipo de dado e restringir o detalhamento. Repita o caso afetado e anexe a evidência.

## Cuidados

Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
