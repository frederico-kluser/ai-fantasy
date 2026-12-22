# SAV-08 — Recuperar a campanha após perda do contexto

[Etapa 06 · Salvar e continuar sem perder o futuro](<../../../ROADMAP.md#sav>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 048 de 136.
- **Pré-requisito** — [SAV-07](<SAV-07.md>) integrada e comprovada.
- **Branch** — `test/sav-08-rehearse-disaster-recovery`.
- **Título do PR** — `test(sav): rehearse disaster recovery`.
- **Área prevista** — `crates/archive`, `kernels/snapshot`, `crates/schema`.

## História e escopo

Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

- **Entrada** — Cópias descartáveis de duas gerações, pontos de falha e comandos confirmados.
- **Entrega** — Recuperação documentada por falha, intervalo potencialmente perdido e primeiro avanço pós-retorno.
- **Referências** — [Checkpoints](<../../engineering/village-checkpoints.md>) · [Ramos](<../../engineering/village-branches.md>) · [Recuperação](<../../engineering/campaign-recovery.md>).

## Funcionamento

Em cópias descartáveis, invalidar o contexto pelo adaptador, encerrar o executor durante a gravação e simular manifesto ilegível. Recriar o dispositivo somente após nova admissão. Localizar a revisão durável mais recente, informar a perda possível e prosseguir sob ordem explícita.

## Testes obrigatórios

1. Falhar logo antes da confirmação de um pagamento e recuperar sem duplicá-lo.
2. Corromper a última cópia e abrir a anterior, com sinalização de recuo.
3. Inutilizar as duas gerações e obter diagnóstico sem gerar um mundo novo.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Em cada corte recuperável o estado após repetir as entradas aceitas coincide com o controle íntegro.
- [ ] Toda perda é limitada ao intervalo anunciado e zero revisões corrompidas ou parciais recebem sucesso.
- [ ] Com todas as cópias inválidas, o chamador recebe falha terminal e os arquivos originais ficam disponíveis para inspeção.

## Evidência e retomada

Entregar manual de recuperação e tabela de falhas. Parar se for necessário reiniciar a GPU do sistema ou tocar na campanha original.

**Bloqueio.** Qualquer pendência em `SAV-08` impede [API-01](<API-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
