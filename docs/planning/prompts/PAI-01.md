# PAI-01 — Representar países e jurisdições sobrepostas

Execute apenas PAI-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — REG-06, POD-02
- **Branch** — `feat/pai-01-track-jurisdiction-and-political-succession`
- **Título do PR** — `feat(polity): track jurisdiction and political succession`

## Objetivo

Representar países e jurisdições sobrepostas. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele competências locais e regionais, territórios lógicos, alianças, mudança de fronteiras e dissoluções. Separe autoridade reivindicada de capacidade efetiva. Versione a atribuição dos indicadores históricos.

Atribua vigência e competência a cada jurisdição. Mudanças de limite territorial devem preservar pessoas, bens e a ligação entre as séries anteriores e posteriores.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Grafo de jurisdições e caso de mudança de soberania. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dois poderes reivindicam uma vila.
- Fusão de municípios.
- País dissolve mantendo dívidas.

## Critérios de aceite

- [ ] Cada obrigação tem destino ou disputa explícita.
- [ ] Reclassificar fronteiras não cria população ou riqueza.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma mudança duplica moradores ou apaga causas.
- **Retomada** — Recompor pelo livro de transferências e identificar o período. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
