# ESC-06 — Sincronizar relógios e trocar a cidade em foco

[Etapa 14 · Ampliar de regiões a países e planeta](<../../../ROADMAP.md#esc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 110 de 136.
- **Pré-requisito** — [ESC-05](<ESC-05.md>) integrada e comprovada.
- **Branch** — `feat/esc-06-synchronize-world-scales`.
- **Título do PR** — `feat(esc): synchronize world scales`.
- **Área prevista** — `kernels/scales`, `kernels/politics`, `crates/page-store`.

## História e escopo

Quem alterna entre população global e uma família precisa reconhecer o mesmo tempo, as mesmas pessoas fixadas e os mesmos fluxos.

- **Entrada** — Cortes por nível, dependências temporais de fronteira e solicitação de mudança de foco.
- **Entrega** — Revisão global com relógio coerente e uma única contribuição por unidade.
- **Referências** — [Perfis de escala](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fontes e limitações](<../research-findings.md>).

## Funcionamento

Particionar o trabalho por intervalos seguros até a próxima interação. A GPU determina barreiras de fronteira e entidades já representadas em detalhe. Remover a contribuição agregada correspondente ao promover uma cidade e restaurá-la ao sair. Nunca publicar uma região além de um compromisso externo pendente.

## Testes obrigatórios

1. Executar a sequência planeta, região, cidade, pessoa e voltar ao planeta.
2. Fazer coincidir imposto nacional e venda local e conferir incidência única.
3. Trocar a ordem de atualização de regiões independentes e comparar o próximo evento.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda revisão tem instante global consistente e cada pessoa ou agregado contribui uma vez por medida.
- [ ] A troca de foco não altera fato fixo, tempo, sorteio ou fluxo já confirmado por outro nível.
- [ ] A troca entre total regional e pessoa detalhada não altera a soma de tributos no caso de incidência simultânea.

## Evidência e retomada

Entregar diagrama das barreiras e tabela de contribuições. Se o relógio ultrapassar um fato, reduzir o intervalo até o primeiro vínculo externo.

**Bloqueio.** Qualquer pendência em `ESC-06` impede [ESC-07](<ESC-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
