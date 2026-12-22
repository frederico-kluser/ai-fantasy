# DET-01 — Fixar unidades, arredondamento e tempo civil

[Etapa 03 · Resolver o tempo e os eventos com resultado reproduzível](<../../../ROADMAP.md#det>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 017 de 136.
- **Pré-requisito** — [VRM-08](<VRM-08.md>) integrada e comprovada.
- **Branch** — `feat/det-01-define-canonical-units`.
- **Título do PR** — `feat(det): define canonical units`.
- **Área prevista** — `crates/schema`, `kernels/time`, `kernels/events`.

## História e escopo

Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

- **Entrada** — Época, calendário, escalas econômicas e taxas com divisão inteira.
- **Entrega** — Tipos canônicos com conversão bidirecional, política de resto e limites de operação.
- **Referências** — [Tempo](<../../engineering/village-time.md>) · [Sorteios](<../../engineering/village-draws.md>) · [Disputas](<../../engineering/village-transactions.md>).

## Funcionamento

Representar tempo em segundos inteiros desde a época, frações por restos explícitos e taxas por escalas versionadas. Usar intermediários com faixa provada. Explicitar o arredondamento de débitos e créditos. Tratar aniversário anterior à fundação e datas civis fora da tabela.

## Testes obrigatórios

1. Converter o início e o fim de 50 anos de 365 dias e recuperar 1.576.800.000 segundos.
2. Distribuir sete unidades por três intervalos e reconciliar o resto sem criar uma oitava.
3. Forçar excesso em produto e recusar a revisão sem saturar o saldo.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda conversão válida de data faz ida e volta e a soma fracionada conserva a quantidade original.
- [ ] Nenhuma transição depende de ponto flutuante ou relógio físico. Cada operação fora de faixa devolve erro com o campo causador.
- [ ] Um aniversário anterior à fundação tem resultado explicitamente definido e sobrevive à conversão do calendário.

## Evidência e retomada

Entregar tabelas de escala, limites e casos de borda. Ampliar o intermediário ou restringir o domínio quando faltar prova de faixa.

**Bloqueio.** Qualquer pendência em `DET-01` impede [DET-02](<DET-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
