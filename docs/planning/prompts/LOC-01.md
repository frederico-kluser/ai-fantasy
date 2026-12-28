# LOC-01 — Portar os controles finitos de histórias possíveis

[Etapa 13 · Simular regiões e retornar a uma localidade](<../../../ROADMAP.md#loc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 097 de 136.
- **Pré-requisito** — [VDA-08](<VDA-08.md>) integrada e comprovada.
- **Branch** — `test/loc-01-port-finite-history-controls`.
- **Título do PR** — `test(loc): port finite history controls`.
- **Área prevista** — `kernels/region`, `kernels/return`, `benches/region`.

## Trabalho anterior

**O que já foi feito.** O [registro de RET-00](<RET-00.md#retomada-do-protótipo-arquivado>) preserva a referência do protótipo. A tarefa original já conta no roteiro legado. Uma correção posterior registra os titulares nas extremidades das janelas da peça F7 na junção de dois períodos.

**O que falta.** Repetir as 4.096 combinações, conferir as 256 junções válidas e provar os titulares de cada extremidade. Comparar dois cálculos independentes no dispositivo. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

- **Entrada** — Controles de RET-00, massas racionais, restrições por janela e casos do titular externo.
- **Entrega** — Dois cálculos independentes em GPU e classificação de validade, suporte e custo.
- **Referências** — [Casos exatos](<../../engineering/reconstruction-oracle.md>) · [Domínio de validade](<../../engineering/gpu-qualification.md#validade-de-simulações-reduzidas>).

## Funcionamento

Recriar na GPU o ensaio de RET-00 com dados congelados. Distinguir viabilidade de frequência e esgotamento de impossibilidade. Calcular massas inteiras por enumeração e recorrência independentes. Verificar titulares nas duas extremidades de janelas concatenadas.

## Testes obrigatórios

1. Conferir os três casos com 4, 1 e 0 caminhos e massas 3, 9, 1 e 3 sobre 16 no primeiro.
2. Cruzar as 4.096 janelas de titularidade e obter 256 válidas e 3.840 recusas.
3. Conferir os 1.022 padrões curtos e os 16.378.752 padrões de 30 dias em páginas limitadas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] As duas direções produzem as mesmas massas e condicionais do controle e detectam a diferença de 5/16 para uniforme e 7/16 para moda.
- [ ] Busca interrompida não declara inviabilidade e uma segunda venda sem reaquisição é sempre recusada.
- [ ] As 4.096 janelas identificam 256 junções legais e 3.840 recusas, preservando os dois titulares externos de cada junção aceita.

## Evidência e retomada

Entregar contadores, frações e primeiras diferenças por janela. Em discordância, reduzir o horizonte até isolar o erro de fronteira.

**Bloqueio.** Qualquer pendência em `LOC-01` impede [LOC-02](<LOC-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
