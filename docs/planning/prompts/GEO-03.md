# GEO-03 — Produzir relevo contínuo entre blocos

[Etapa 04 · Gerar o território do Mundo Base na GPU](<../../../ROADMAP.md#geo>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 027 de 136.
- **Pré-requisito** — [GEO-02](<GEO-02.md>) integrada e comprovada.
- **Branch** — `feat/geo-03-generate-height-fields`.
- **Título do PR** — `feat(geo): generate height fields`.
- **Área prevista** — `kernels/geography`, `crates/world-schema`.

## História e escopo

Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

- **Entrada** — Semente, coordenadas, tabela de escalas e limiar costeiro.
- **Entrega** — Campos inteiros de altura, inclinação e cobertura de água por célula.
- **Referências** — [Receitas e dimensões](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fronteira de execução](<../../architecture/adr/0090-native-gpu-engine.md#fronteira-de-execução>).

## Funcionamento

Combinar camadas inteiras de relevo endereçadas por posição global, escala e semente. Interpolar com arredondamento fixo. Classificar altitude, inclinação e mar com limiares explícitos. Manter a mesma função para uma página isolada e para a grade completa.

## Testes obrigatórios

1. Gerar página central isolada e comparar com o recorte da grade.
2. Fixar uma planície e conferir inclinação nula e células no nível do mar.
3. Inverter a sequência dos blocos e comparar elevações e classes.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Zero descontinuidade introduzida pelo corte de página. Elevações permanecem dentro da faixa declarada.
- [ ] A mesma semente reproduz todos os valores e duas sementes de controle têm diferenças previstas em pontos registrados.
- [ ] Amostras de costa e o valor exato do limiar são classificados da mesma forma na página isolada e no mapa inteiro.

## Evidência e retomada

Registrar amostras de borda, extremos e histograma. Rever interpolação e uso de coordenadas locais em caso de costura.

**Bloqueio.** Qualquer pendência em `GEO-03` impede [GEO-04](<GEO-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
