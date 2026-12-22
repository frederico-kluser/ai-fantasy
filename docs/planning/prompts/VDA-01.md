# VDA-01 — Integrar ciclos materiais, pessoais e coletivos

[Etapa 12 · Qualificar a vila por cinquenta anos](<../../../ROADMAP.md#vda>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 089 de 136.
- **Pré-requisito** — [ORG-08](<ORG-08.md>) integrada e comprovada.
- **Branch** — `feat/vda-01-integrate-village-calendar`.
- **Título do PR** — `feat(vda): integrate village calendar`.
- **Área prevista** — `kernels/village`, `crates/engine`, `benches/village`.

## História e escopo

Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

- **Entrada** — Regras das etapas pessoais e coletivas, agenda e dependências entre eventos simultâneos.
- **Entrega** — Executor integrado da vila com fases, limite de reações e efeitos cruzados reproduzíveis.
- **Referências** — [Perfis e amostras](<../../engineering/gpu-qualification.md#matriz-de-qualificação>) · [Hipóteses](<../../engineering/historical-validation.md>).

## Funcionamento

Compor por instante ambiente, fatos devidos, elegibilidade, propostas, arbitragem, efeitos e exposição. Tornar explícito quando uma consequência pode produzir trabalho no mesmo instante. Ligar produção, cuidado, morte, migração e poder à agenda comum. Fixar limite de reações por causa.

## Testes obrigatórios

1. Fazer coincidir venda, falecimento e pagamento e conferir a ordem especificada.
2. Cortar o tempo antes e depois da virada de ano e comparar com avanço contínuo.
3. Construir uma cadeia sem término e recusar a candidata com a causa inicial.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todas as transições pertencem a uma fase e toda reação vence em fase posterior ou novo instante válido.
- [ ] A mesma campanha mantém a ordem lógica sob repartição e termina sem eventos devidos esquecidos.
- [ ] Todos os lançamentos da venda simultânea ao óbito continuam reconciliados no primeiro instante do ano seguinte.

## Evidência e retomada

Publicar a tabela de fases e uma virada de ano anotada. Corrigir a primeira dependência circular antes do ensaio longo.

**Bloqueio.** Qualquer pendência em `VDA-01` impede [VDA-02](<VDA-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
