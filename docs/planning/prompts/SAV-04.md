# SAV-04 — Restaurar o estado executável em outra sessão

[Etapa 06 · Salvar e continuar sem perder o futuro](<../../../ROADMAP.md#sav>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 044 de 136.
- **Pré-requisito** — [SAV-03](<SAV-03.md>) integrada e comprovada.
- **Branch** — `feat/sav-04-resume-in-fresh-process`.
- **Título do PR** — `feat(sav): resume in fresh process`.
- **Área prevista** — `crates/archive`, `kernels/snapshot`, `crates/schema`.

## Trabalho anterior

**O que já foi feito.** A [retomada da cena](<../../evaluation/2026-12-23-port-verification.md#falha-em-aberto-na-retomada-da-cena>) passou por gravação e leitura. A operação `resume` excedeu o prazo. O [#172](https://github.com/frederico-kluser/ai-fantasy/pull/172) adicionou rastreio à carga.

**O que falta.** Localizar a causa com o processo a frio e repetir a sequência de DT-05 em [dívidas técnicas](<../technical-debt.md#quando-pagar-cada-dívida>). Em outra sessão, comparar o futuro com a execução direta, incluindo sorteios e vencimentos. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

- **Entrada** — Checkpoint íntegro do meio do mês, diário e cliente em processo novo.
- **Entrega** — Campanha reaberta pronta para avançar, com agenda e identidade lógica restauradas.
- **Referências** — [Checkpoints](<../../engineering/village-checkpoints.md>) · [Ramos](<../../engineering/village-branches.md>) · [Recuperação](<../../engineering/campaign-recovery.md>).

## Funcionamento

Validar a cadeia e os limites antes de materializar páginas. Recriar índices derivados na GPU, reinstalar agenda, compromisso futuro, restos e versões. Comparar o selo antes de liberar comandos. Reaplicar somente entradas confirmadas posteriores ao último checkpoint na própria GPU.

## Testes obrigatórios

1. Salvar no dia 15, encerrar o processo e continuar até o dia 30.
2. Restaurar um empréstimo vencendo no primeiro instante após a carga.
3. Alterar a próxima posição de sorteio e bloquear a publicação restaurada.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A retomada coincide com a execução ininterrupta em cada selo diário, vencimento e próximo sorteio nos três tamanhos de vila.
- [ ] Arquivo divergente permanece intocado e não substitui a campanha já aberta.
- [ ] Nenhuma entrada coberta pelo checkpoint é aplicada novamente durante a leitura do diário posterior.

## Evidência e retomada

Anexar dois históricos comparados e latência de carga fria. Se divergir, localizar o primeiro campo ausente no checkpoint.

**Bloqueio.** Qualquer pendência em `SAV-04` impede [SAV-05](<SAV-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
