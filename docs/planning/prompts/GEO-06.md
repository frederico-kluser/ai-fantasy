# GEO-06 — Relacionar biomas, reservas e regeneração

[Etapa 04 · Gerar o território do Mundo Base na GPU](<../../../ROADMAP.md#geo>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 030 de 136.
- **Pré-requisito** — [GEO-05](<GEO-05.md>) integrada e comprovada.
- **Branch** — `feat/geo-06-replenish-natural-stocks`.
- **Título do PR** — `feat(geo): replenish natural stocks`.
- **Área prevista** — `kernels/geography`, `crates/world-schema`.

## História e escopo

Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

- **Entrada** — Classes ambientais, reservas iniciais, taxas de reposição e pedidos de extração.
- **Entrega** — Inventário renovável e finito com saldo, origem, capacidade e resto por célula.
- **Referências** — [Receitas e dimensões](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fronteira de execução](<../../architecture/adr/0090-native-gpu-engine.md#fronteira-de-execução>).

## Funcionamento

Derivar classes de solo e vegetação de altitude, umidade e temperatura. Atribuir estoques iniciais, capacidade, taxa e resto de regeneração. Conciliar extrações simultâneas com a água da mesma bacia. Permitir recursos finitos sem reposição.

## Testes obrigatórios

1. Retirar 8 de uma reserva de 10 e limitar duas novas solicitações de 2.
2. Dividir um período de regeneração fracionária e conferir o resto.
3. Aplicar seca e impedir reposição que depende de água ausente.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Os saldos ficam entre zero e a capacidade e toda extração gera recibo de origem e quantidade.
- [ ] O mesmo histórico climático e de uso produz a mesma disponibilidade após reparticionar o tempo.
- [ ] Quando as duas últimas solicitações disputam duas unidades, a soma de entregas adicionais é exatamente dois.

## Evidência e retomada

Anexar catálogo e livros de três recursos. Rever a ordem de renovação e uso se algum estoque ganhar unidades.

**Bloqueio.** Qualquer pendência em `GEO-06` impede [GEO-07](<GEO-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
