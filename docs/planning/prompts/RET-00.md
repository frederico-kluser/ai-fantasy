# RET-00 — Verificar a existência e a distribuição dos passados em domínios pequenos

## Retomada do protótipo arquivado

**O que já foi feito.** A tarefa original já conta no roteiro legado. Uma correção posterior registra os titulares nas extremidades das janelas da peça F7 na junção de dois períodos. A [cópia recuperada](<../legacy/ret-00.patch>) e a [base para reprodução](<../legacy/README.md>) preservam o trabalho de dezembro.

**O que falta.** Repetir as 4.096 combinações, conferir as 256 junções válidas e provar os titulares de cada extremidade. Comparar dois cálculos independentes no dispositivo. O próximo uso está em [LOC-01](<LOC-01.md>). As instruções abaixo documentam a tarefa histórica.

Execute apenas RET-00 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — PES-01, BASE-03
- **Branch** — `test/ret-00-check-conditional-histories`
- **Título do PR** — `test(return): check exact support and weights of hidden histories`

## Objetivo

Verificar a existência e a distribuição dos passados em domínios pequenos. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Construa uma referência finita independente do motor regional. Use as três provas de E3 no ROADMAP e os dados publicados em R14. Enumere os pares de união e óbito no Vale, verifique o modelo de reflexão binária e derive as massas do caso de 30 dias em duas direções com inteiros exatos. Distinga encontrar um passado de amostrar a distribuição correta. Não implemente a vila, o aprendizado ou a interface de retorno.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Casos fechados, enumerador, verificador independente, tabelas de massa, restrições mínimas e relatório de limites em eval/reconstruction/oracle/. Entregue a APR-01 o contrato de âncoras, classes, suporte, proveniência e exemplos impossíveis. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Enumerar os seis pares livres e repetir com união A–C e morte de D documentadas, depois com união A–B fixada e B ausente no ano 5.
- Tentar segunda venda de F7 sem reaquisição, unir janelas com titulares incompatíveis e inverter a ordem de consulta de Vale e Porto.
- Comparar distribuição proporcional, uniforme e escolha sempre modal. Calcular a distância de variação total em frações.
- Conferir os 1.022 caminhos binários de 1 a 9 dias e a restrição de 1.825 reflexões em 3.650 dias. Usar r/n apenas com dias permutáveis.
- Comparar as três versões de 30 dias por soma direta e recorrência reversa. Esgotar deliberadamente a busca antes de uma prova.

## Critérios de aceite

- [ ] Há 4, 1 e 0 caminhos nos três cenários. As massas de CC, CD, DC e DD são 3/16, 9/16, 1/16 e 3/16. A venda duplicada é recusada.
- [ ] A distância de variação total é 5/16 para o uniforme e 7/16 para a moda. O controle binário fecha o total sem forçar a última decisão fora do suporte.
- [ ] As duas direções concordam nas massas exatas dos 16.378.752 padrões de 30 dias e nas probabilidades condicionais do dia 16 em cada variante.
- [ ] Impossibilidade provada, candidato válido, esgotamento inconclusivo e erro de contrato permanecem distintos. Nenhuma tentativa publica uma fração do intervalo.

## Bloqueios e retomada

- **Sinal de bloqueio** — O controle confunde existência, peso e falta de tempo, ou depende de resultados ainda indisponíveis da vila.
- **Retomada** — Reduzir o modelo, enumerar o suporte e conferir os dois sentidos da soma. Documentar inviabilidade pode encerrar a pesquisa sobre uma hipótese, mas não dispensa demonstrar a correção da referência. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
