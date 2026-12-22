# GEO-07 — Selecionar sítios e ligar rotas transitáveis

[Etapa 04 · Gerar o território do Mundo Base na GPU](<../../../ROADMAP.md#geo>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 031 de 136.
- **Pré-requisito** — [GEO-06](<GEO-06.md>) integrada e comprovada.
- **Branch** — `feat/geo-07-connect-settlement-sites`.
- **Título do PR** — `feat(geo): connect settlement sites`.
- **Área prevista** — `kernels/geography`, `crates/world-schema`.

## História e escopo

Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

- **Entrada** — Aptidão do solo, água, obstáculos, número de sítios e distância mínima.
- **Entrega** — Assentamentos válidos e rede de rotas com custo e capacidade por trecho.
- **Referências** — [Receitas e dimensões](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fronteira de execução](<../../architecture/adr/0090-native-gpu-engine.md#fronteira-de-execução>).

## Funcionamento

Pontuar locais por água, solo, risco e distância mínima. Resolver empates por identificador estável e construir caminhos com custos inteiros. Separar isolamento permitido de fundação impossível. Expor rotas funcionais, duração e capacidade para a simulação.

## Testes obrigatórios

1. Um paredão com uma passagem força a rota pelo único acesso.
2. Duas candidatas de nota igual preservam a escolha quando a lista é invertida.
3. Uma ilha inacessível com conectividade obrigatória impede a fundação.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todos os sítios respeitam distância e recursos mínimos e cada caminho atravessa apenas arestas permitidas.
- [ ] A duração confere com a soma dos custos e todo isolamento tem classificação visível.
- [ ] O caminho do obstáculo inclui a única passagem possível e nenhuma aresta atravessa uma célula interditada.

## Evidência e retomada

Publicar ranking e caminhos dos casos mínimos. Reavaliar o grafo antes de aceitar uma fundação desconectada.

**Bloqueio.** Qualquer pendência em `GEO-07` impede [GEO-08](<GEO-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
