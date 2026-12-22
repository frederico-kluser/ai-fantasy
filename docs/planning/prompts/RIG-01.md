# RIG-01 — Fixar o contrato do motor e os casos herdados

[Etapa 01 · Provar Rust na placa de referência](<../../../ROADMAP.md#rig>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 001 de 136.
- **Pré-requisito** — Decisão D-44 e integração deste roteiro.
- **Branch** — `docs/rig-01-freeze-native-contract`.
- **Título do PR** — `docs(rig): freeze native contract`.
- **Área prevista** — `docs/planning`, `docs/engineering`.

## História e escopo

Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

- **Entrada** — Tabela de 125 IDs de `b5b06fd` e evidências disponíveis na pausa.
- **Entrega** — Matriz de decisões por ID e cinco conjuntos mínimos de entradas e saídas verificáveis.
- **Referências** — [Decisão de plataforma](<../../architecture/adr/0090-native-gpu-engine.md>) · [Transição](<../../../ROADMAP.md#transição>).

## Funcionamento

Inventariar os 125 IDs antigos, a pausa e as pontas locais por revisão. Selecionar entradas sintéticas com saída esperada explícita para tempo, família, crédito, autoria e retorno. Marcar a origem e a decisão de reaproveitar, refazer ou retirar. Registrar a fronteira entre aplicação, host e GPU.

## Testes obrigatórios

1. Classificar cada ID uma vez e conferir o total por destino.
2. Ler o caso do inventor e localizar a condição com e sem grupo.
3. Tentar promover uma prova TypeScript a execução nativa e exigir recusa.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] 125 destinos rastreáveis e ao menos um vetor completo em cada um dos cinco domínios.
- [x] Zero dependências de cliente, serviço remoto ou execução antiga no contrato público.
- [x] Recontar a matriz e identificar as 60 integrações históricas sem atribuir a elas crédito de implementação nativa.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-22-rig-01-gpu.md>) · [PR 160](https://github.com/frederico-kluser/ai-fantasy/pull/160)

Anexar matriz de origem e vetores legíveis. Em lacuna, recuperar a fonte ou documentar a retirada antes de congelar o conjunto.

**Bloqueio.** Qualquer pendência em `RIG-01` impede [RIG-02](<RIG-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
