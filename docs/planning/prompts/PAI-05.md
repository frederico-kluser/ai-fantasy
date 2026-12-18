# PAI-05 — Validar países antes de aprender o nível mundial

Execute apenas PAI-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — PAI-04, RET-07
- **Branch** — `test/pai-05-certify-regional-histories-for-world-training`
- **Título do PR** — `test(polity): certify regional histories for world training`

## Objetivo

Validar países antes de aprender o nível mundial. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Acompanhe trocas, conflitos, deslocamentos, mudança tecnológica e retornos de foco numa reserva de países. Exclua histórias reconstruídas da referência direta. Compare com série simples e limiares registrados.

Exija evidência nacional específica para cada mecanismo. Se o controle histórico só cobrir uma época, limite a afirmação e reserve dados distintos para o ensaio planetário.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Catálogo de regiões elegíveis, lacunas de domínio e relatório de paridade. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Retorno após mudança de fronteira.
- Região isolada.
- Reconstrução conflitante com migração.

## Critérios de aceite

- [ ] Somente conjuntos rastreáveis e aprovados entram como evidência regional.
- [ ] Desvios fora do domínio ficam identificados e preservam perfil anterior.

## Bloqueios e retomada

- **Sinal de bloqueio** — Mistura de dados imputados com observados ou falha em país crítico.
- **Retomada** — Segregar versão e reavaliar a cobertura. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
