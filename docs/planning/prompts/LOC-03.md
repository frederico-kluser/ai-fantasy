# LOC-03 — Propor transições regionais com suporte declarado

[Etapa 13 · Simular regiões e retornar a uma localidade](<../../../ROADMAP.md#loc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 099 de 136.
- **Pré-requisito** — [LOC-02](<LOC-02.md>) integrada e comprovada.
- **Branch** — `feat/loc-03-predict-regional-transitions`.
- **Título do PR** — `feat(loc): predict regional transitions`.
- **Área prevista** — `kernels/region`, `kernels/return`, `benches/region`.

## História e escopo

Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

- **Entrada** — Resumos de entrada, estrato, horizonte e referência simples congelada.
- **Entrega** — Proposta regional com suporte, dispersão e política de retorno ao detalhe.
- **Referências** — [Casos exatos](<../../engineering/reconstruction-oracle.md>) · [Domínio de validade](<../../engineering/gpu-qualification.md#validade-de-simulações-reduzidas>).

## Funcionamento

Na GPU construir uma referência simples por estrato e uma candidata com interações. Prever quantidades, dispersão e dependências entre demografia, trabalho e preços. Limitar candidatos ao domínio observado e calcular erro antes de condicionar a fatos externos. Fora dele, encaminhar para detalhe integral na GPU.

## Testes obrigatórios

1. Pedir previsão de cidade isolada e de par com mercado comum.
2. Comparar a previsão congelada com a referência detalhada antes de revelar os totais.
3. Remover um estrato inteiro e exigir sinal de falta de suporte.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todo resultado identifica origem, faixa de validade e incerteza e nenhum recebe o futuro como entrada.
- [ ] Uma candidata só é escolhida no estrato em que vence a referência segundo o protocolo. O caminho integral permanece disponível no dispositivo.
- [ ] Retirar todo o suporte de um estrato impede o uso da aproximação naquele estrato antes de confirmar um efeito.

## Evidência e retomada

Publicar perdas por horizonte e estrato. Se nenhuma candidata servir, manter o detalhe e reavaliar capacidade sem reduzir a população.

**Bloqueio.** Qualquer pendência em `LOC-03` impede [LOC-04](<LOC-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
