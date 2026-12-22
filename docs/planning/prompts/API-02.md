# API-02 — Avançar até uma data, pausar e continuar

[Etapa 07 · Observar e dirigir o avanço pela biblioteca](<../../../ROADMAP.md#api>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 050 de 136.
- **Pré-requisito** — [API-01](<API-01.md>) integrada e comprovada.
- **Branch** — `feat/api-02-control-simulation-progress`.
- **Título do PR** — `feat(api): control simulation progress`.
- **Área prevista** — `crates/engine`, `crates/protocol`, `examples/native`.

## História e escopo

Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

- **Entrada** — Estado aberto, alvo de tempo, revisão esperada e identificador da solicitação.
- **Entrega** — Controle de avanço idempotente e recibos de progresso, pausa, retomada e cancelamento.
- **Referências** — [Fachada prevista](<../../../ROADMAP.md#contrato-público-proposto>) · [Perspectivas](<../../engineering/village-archive.md>).

## Funcionamento

Receber data alvo e identificador de operação. O host envia trabalho limitado e a GPU escolhe eventos e resolve cortes. Devolver último instante confirmado, destino e estado do pedido. Pausa preserva o objetivo, cancelamento remove apenas o restante. Interrupções de segurança têm precedência.

## Testes obrigatórios

1. Pausar durante viagem e continuar até o destino original.
2. Cancelar duas vezes depois de confirmar um dia e conservar o dia publicado.
3. Solicitar recuo no tempo e receber instrução de abrir um ramo anterior.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O relógio confirmado é monotônico no ramo e nunca excede o destino, inclusive se a pausa coincidir com o último evento.
- [ ] Repetir o pedido com o mesmo identificador não duplica trabalho confirmado nem efeitos.
- [ ] Cancelar o destino conserva o último avanço aceito e permite solicitar outra data sem perder a campanha.

## Evidência e retomada

Guardar linha de comandos e confirmações. Em avanço excessivo, rever a condição de corte no dispositivo.

**Bloqueio.** Qualquer pendência em `API-02` impede [API-03](<API-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
