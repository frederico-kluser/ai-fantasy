# ADR 0058 — Vincular a produção à agenda, à fonte e ao estoque livre

- **Status** Proposto
- **Data** 2026-12-22
- **Decisores** @frederico-kluser
- **Relacionado** ECO-02, [pesquisa R10](<../../studies/AI-Fantasy-Pesquisa.md#r10--estoques-poder-de-compra-e-controle-do-moinho>),
  [inventário](<0054-village-economy.md>), [produção](<../../engineering/village-production.md>)

## Contexto

A linha de produção do livro admite um crédito de mercadoria. Isolada, essa
linha não prova que alguém trabalhou, que houve grão suficiente ou que a
máquina funcionava. Dois turnos podem reivindicar os mesmos quilos. Uma
interrupção pode deixar tempo empregado e material livre ou destruir parte dele.

## Decisão

1. Reconstituir a jornada e o estoque de abertura pelos contratos de LAR-06
   e ECO-01. Vincular cada pedido ao fato de trabalho aceito e a um intervalo
   efetivo contido no turno. A conta de origem da remuneração opera a oficina.
2. Dar à fonte natural um potencial finito por estação. Reservar por lote
   e por conta antes de transformar. Concorrer no início, fechar na saída
   e liberar antes de iniciar a próxima operação no mesmo segundo.
3. Registrar o mínimo entre lotes disponíveis, minutos realizados e capacidade
   da máquina. Desgastar por lote. Registrar matéria consumida, produção
   e perdas em quilos inteiros. A baixa de estoque usa o destino existente
   `LOSS` do livro. O diário da receita separa transformação e desperdício.
4. Permitir que um novo turno retome o trabalho parcial uma única vez depois
   de reservar novamente o material disponível. Uma perda na parada inutiliza
   o progresso parcial. Reconstruir a prova pelo diário de entrada validado.
5. Manter a origem física de cada débito. Emitir uma raiz por produto,
   associada aos insumos e às operações do livro no mesmo fechamento.
   Falhas estruturais descartam todo o rascunho.

## Consequências

O caso é um recorte de uma oficina por dia, com ofertas conhecidas e pagamento
previsto para a virada. O perfil conserva compromissos de trabalho e não
antecipa liquidação, empréstimos, custos ou lucro. ECO-03 trata as condições
de contratação e o risco da folha. A agenda continua ocupada até o fim do
turno mesmo se a transformação parar antes. O tempo de máquina em uso
é limitado ao intervalo de transformação. A suspensão de uma receita
consiste em retirar seus pedidos e reproduzir a partir da abertura.
