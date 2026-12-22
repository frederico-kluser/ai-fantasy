# ORG-07 — Separar inovação, propriedade e conhecimento

[Etapa 11 · Simular cultura, organização e inovação](<../../../ROADMAP.md#org>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 087 de 136.
- **Pré-requisito** — [ORG-06](<ORG-06.md>) integrada e comprovada.
- **Branch** — `test/org-07-isolate-innovation-effects`.
- **Título do PR** — `test(org): isolate innovation effects`.
- **Área prevista** — `kernels/society`, `kernels/technology`, `kernels/institutions`.

## História e escopo

Quem estuda mudanças sociais precisa ver quem sabia de uma prática, quem tinha autoridade e quem pagou o custo da transformação.

- **Entrada** — Vilas pareadas, propriedade do moinho, datas de notícia e oferta de técnica.
- **Entrega** — Contrastes de produtividade, trabalho, renda e custos de quem adotou ou recusou.
- **Referências** — [Aprendizagem](<../../engineering/village-skills.md>) · [Regressão do inventor](<../retomada-2026-12-22-inventor.patch>) · [E2](<../../../ROADMAP.md#e2>).

## Funcionamento

Fixar cenários irmãos que cruzem oferta da técnica, propriedade da oficina e data de chegada da notícia. Compartilhar ocasiões aleatórias correspondentes e manter escolhas exclusivas independentes. Medir adoção, produtividade, trabalho deslocado, renda e acesso ao alimento por grupo.

## Testes obrigatórios

1. Comparar duas vilas iguais sem intervenção e exigir trajetórias equivalentes.
2. Atribuir a venda sem revelar a técnica e impedir ganho técnico precoce.
3. Introduzir oferta recusada e medir o custo da tentativa sem inventar benefício.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada diferença pós-intervenção liga-se a um caminho causal observado e a primeira diferença nunca antecede o tratamento.
- [ ] Resultados incluem recusas e custos, distinguem possibilidade de uso, execução e efeito distributivo.
- [ ] A mera notícia de uma venda preserva o rendimento técnico até existir execução documentada do novo processo.

## Evidência e retomada

Entregar tabela de pares e primeira divergência. Se o controle sem intervenção divergir, rever o endereçamento dos sorteios.

**Bloqueio.** Qualquer pendência em `ORG-07` impede [ORG-08](<ORG-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
