# GEO-04 — Construir drenagem e reservas de água

[Etapa 04 · Gerar o território do Mundo Base na GPU](<../../../ROADMAP.md#geo>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 028 de 136.
- **Pré-requisito** — [GEO-03](<GEO-03.md>) integrada e comprovada.
- **Branch** — `feat/geo-04-route-surface-water`.
- **Título do PR** — `feat(geo): route surface water`.
- **Área prevista** — `kernels/geography`, `crates/world-schema`.

## História e escopo

Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

- **Entrada** — Relevo, precipitação inicial, capacidade de retenção e saídas do território.
- **Entrega** — Rede de drenagem ordenada, bacias identificadas e livro de água.
- **Referências** — [Receitas e dimensões](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fronteira de execução](<../../architecture/adr/0090-native-gpu-engine.md#fronteira-de-execução>).

## Funcionamento

Atribuir direção de escoamento por ordem estrita de cota e desempate estável. Classificar saída, lago ou bacia fechada. Acumular fluxo na GPU por níveis sem depender da ordem dos blocos. Ligar extração futura à disponibilidade renovável da bacia.

## Testes obrigatórios

1. Conferir uma encosta de quatro células com chuvas 1, 2, 3 e 4 e saída total 10.
2. Fechar uma depressão plana e conservar o excedente em reservatório.
3. Cruzar duas páginas e contabilizar a vazão de fronteira uma vez.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda trajetória termina em destino declarado e nenhuma bacia contém ciclo inválido.
- [ ] Entrada mais estoque inicial equivale a saída, perdas explícitas e estoque final, por bacia e na soma.
- [ ] A encosta de controle termina com fluxo 10 e a depressão conserva o total que não possui caminho de saída.

## Evidência e retomada

Anexar ordem de drenagem e balanço. Em ciclo, corrigir o desempate do relevo antes de acumular água.

**Bloqueio.** Qualquer pendência em `GEO-04` impede [GEO-05](<GEO-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
