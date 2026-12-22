# GEO-01 — Versionar a receita de fundação

[Etapa 04 · Gerar o território do Mundo Base na GPU](<../../../ROADMAP.md#geo>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 025 de 136.
- **Pré-requisito** — [DET-08](<DET-08.md>) integrada e comprovada.
- **Branch** — `feat/geo-01-validate-world-recipe`.
- **Título do PR** — `feat(geo): validate world recipe`.
- **Área prevista** — `kernels/geography`, `crates/world-schema`.

## História e escopo

Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

- **Entrada** — Parâmetros explícitos de território, topologia e ocupação pretendida.
- **Entrega** — Receita normalizada, custo previsto e diagnóstico de parâmetros inviáveis.
- **Referências** — [Receitas e dimensões](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fronteira de execução](<../../architecture/adr/0090-native-gpu-engine.md#fronteira-de-execução>).

## Funcionamento

Definir semente, versão de regras, largura, altura, vizinhança, limites, escala, densidade e quantidade de localidades. O host verifica tipos e orçamento. O dispositivo resolve viabilidade espacial. Congelar a receita canônica antes de qualquer decisão de geração.

## Testes obrigatórios

1. Comparar a mesma receita com ordem de campos diferente.
2. Pedir grade de dimensão zero ou multiplicação impossível e recusar antes da carga.
3. Pedir mais assentamentos que células elegíveis e obter insuficiência explícita.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Parâmetros equivalentes resultam no mesmo identificador de receita. Cada configuração inválida informa a restrição violada.
- [ ] Nenhum ajuste automático de semente, população, geografia ou precisão para caber no orçamento.
- [ ] A receita rejeitada mantém a configuração anterior íntegra e deixa zero páginas de mundo parcialmente publicadas.

## Evidência e retomada

Entregar três receitas mínimas válidas e um catálogo de recusas. Em ambiguidade, versionar o parâmetro e impedir interpretação implícita.

**Bloqueio.** Qualquer pendência em `GEO-01` impede [GEO-02](<GEO-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
