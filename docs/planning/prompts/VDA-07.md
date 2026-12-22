# VDA-07 — Comparar as vilas gêmeas ao longo de décadas

[Etapa 12 · Qualificar a vila por cinquenta anos](<../../../ROADMAP.md#vda>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 095 de 136.
- **Pré-requisito** — [VDA-06](<VDA-06.md>) integrada e comprovada.
- **Branch** — `test/vda-07-compare-matched-villages`.
- **Título do PR** — `test(vda): compare matched villages`.
- **Área prevista** — `kernels/village`, `crates/engine`, `benches/village`.

## História e escopo

Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

- **Entrada** — Fundações irmãs, perfis domésticos, intervenção técnica e choques comuns.
- **Entrega** — Mapa de diferenças causais e distribuições por grupo, período e tratamento.
- **Referências** — [Perfis e amostras](<../../engineering/gpu-qualification.md#matriz-de-qualificação>) · [Hipóteses](<../../engineering/historical-validation.md>).

## Funcionamento

Aplicar o ensaio de inovação a mundos pareados sob regimes diferentes de propriedade e sob choques comuns. Separar oportunidade, aceitação, rendimento por trabalho e efeito em outros lares. Comparar distribuições e incerteza por fundação independente. Inspecionar mudança no começo e no fim da campanha.

## Testes obrigatórios

1. Verificar igualdade até o instante da oferta.
2. Excluir a técnica nos dois lados e recuperar equivalência.
3. Comparar unidades de renda, horas e consumo por grupo com a soma econômica da vila.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O controle negativo tem diferença zero e cada contraste usa o denominador previsto, incluindo quem recusou a inovação.
- [ ] O relatório localiza a primeira diferença e explicita a incerteza sem exigir um resultado favorável à técnica.
- [ ] A soma dos efeitos por grupo coincide com o agregado da vila, preservando a origem de cada fluxo entre grupos.

## Evidência e retomada

Entregar tabela dos pares e seus efeitos. Se houver confusão entre notícia e tratamento, refazer o desenho antes de repetir em outra amostra.

**Bloqueio.** Qualquer pendência em `VDA-07` impede [VDA-08](<VDA-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
