# DIL-03 — Verificar que uma história de vida muda decisões

## Retomada do protótipo arquivado

**O que já foi feito.** A experiência de 48 trajetórias e 72 pares registrou a primeira escolha diferente em 12 pares e preservou os 12 controles cegos. A [cópia recuperada](<../legacy/dil-03.patch>) e a [base para reprodução](<../legacy/README.md>) preservam o trabalho de dezembro.

**O que falta.** Reproduzir os pares no motor nativo, localizar o primeiro fato que muda a decisão e conferir os efeitos públicos e privados sem revelar o antecedente oculto. O próximo uso está em [COG-08](<COG-08.md>). As instruções abaixo documentam a tarefa histórica.

Execute apenas DIL-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — DIL-02, MEN-07, VID-07
- **Branch** — `test/dil-03-compare-life-histories-under-matched-conditions`
- **Título do PR** — `test(mind): compare life histories under matched conditions`

## Objetivo

Verificar que uma história de vida muda decisões. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare famílias com a mesma condição presente e diferenças passadas isoladas. Observe primeiro desvio, alternativa disponível, inação e eventos tardios. Inclua um controle sem acesso ao fato.

Compare histórias com os mesmos fatos públicos e acesso privado diferente. Localize a primeira escolha que mudou por uma lembrança disponível naquela data.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Relatório de trajetórias individuais com sementes, pares e exceções. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Infância com despejo ou estabilidade.
- Falsa notícia corrigida em segredo.
- Mesmo contexto sem pista.

## Critérios de aceite

- [ ] Cada alteração atribuída à experiência tem caminho causal observável.
- [ ] Ausência de reação permanece um resultado válido e o controle cego preserva a igualdade esperada.

## Bloqueios e retomada

- **Sinal de bloqueio** — Diferença explicada pela troca de todos os sorteios.
- **Retomada** — Isolar o fluxo alterado e repetir o par. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
