# PSI-03 — Fazer emoções e estresse persistirem pelo tempo certo

Execute apenas PSI-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — VID-02, PSI-01
- **Branch** — `feat/psi-03-carry-emotions-and-stress-across-activities`
- **Título do PR** — `feat(mind): carry emotions and stress across activities`

## Objetivo

Fazer emoções e estresse persistirem pelo tempo certo. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R04, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Conecte emoção a causa, pessoa ou situação. Defina acúmulo, recuperação, expressão observável e sobrecarga. Recalibre as taxas breves da cena para intervalos longos.

Ancore cada emoção na última mudança efetiva. Calcule a evolução pelo tempo acumulado, com arredondamento definido e sem reinicializar o corpo ao mudar de cena. Para conferir o transporte de restos, use a tendência de justiça do legado como controle separado das curvas emocionais.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Curvas inteiras versionadas e exemplos de recuperação por atividade. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Medo antes de dormir.
- Conflito com uma pessoa entre três.
- Segunda ofensa durante recuperação.
- Aplicar a queda diária de 10% sobre 1.000 em 24 horas e em duas janelas de 12 horas.

## Critérios de aceite

- [ ] Decaimento preserva limites e equivalência temporal.
- [ ] Quem nota tensão não recebe a lembrança privada associada.
- [ ] Na campanha o controle termina em 900 nos dois cortes. A reprodução antiga preserva inclusive o resultado 1.000 da divisão legada em duas janelas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Saturação permanente causada pela unidade errada.
- **Retomada** — Comparar a curva curta com o avanço por dia. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
