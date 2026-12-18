# HIS-02 — Harmonizar observações sem misturar sociedades

Execute apenas HIS-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — HIS-01
- **Branch** — `feat/his-02-harmonize-historical-indicators-and-masks`
- **Título do PR** — `feat(eval): harmonize historical indicators and masks`

## Objetivo

Harmonizar observações sem misturar sociedades. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R11, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina períodos, deflatores quando pertinentes, faixas etárias, trabalho informal e incerteza documental. Separe treinamento, validação e reserva por grupos de histórias, locais e tempo antes do ajuste.

Aplique uma máscara de observação a cada variável. Diferencie zero, lacuna, sub-registro, ausência estrutural e universo incompatível. Lacre blocos próprios para vila, poder e conflitos nacionais e planeta. Mantenha derivados e edições da mesma amostra no mesmo conjunto.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Conversores versionados e manifesto de partições com exemplos sintéticos. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Moedas não comparáveis.
- Dois nomes da mesma região.
- Valor ausente contra valor zero.
- Converter lacuna em zero ou deixar uma família de histórias atravessar calibração e reserva de outra escala.

## Critérios de aceite

- [ ] Cada transformação é reproduzível e conserva a origem.
- [ ] Histórias correlacionadas ficam na mesma partição e a reserva permanece fechada.
- [ ] Nenhuma família vaza entre partições. Origem, unidade, exposição, direito de uso, tipo de falta e motivo de exclusão são recuperáveis.

## Bloqueios e retomada

- **Sinal de bloqueio** — Vazamento entre lotes ou denominador incompatível.
- **Retomada** — Refazer partições antes de treinar. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
