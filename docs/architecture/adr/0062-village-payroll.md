# ADR 0062 — Apurar o trabalho antes de liquidar a folha

- **Status** Proposto
- **Data** 2026-12-22
- **Decisores** @frederico-kluser
- **Relacionado** ECO-03, [R10](<../../studies/AI-Fantasy-Pesquisa.md#r10--estoques-poder-de-compra-e-controle-do-moinho>),
  [produção](<0058-village-production.md>), [capacidade funcional](<0056-village-health.md>),
  [contratos e folha](<../../engineering/village-payroll.md>)

## Contexto

A prévia de caixa de uma oportunidade em LAR-06 evita prometer dinheiro
indisponível naquele ensaio. No emprego já aceito, recusar trabalho passado
por falta de caixa apagaria direitos do trabalhador. Pagar o turno inteiro
por ter lugar reservado também confundiria programação e execução.
Precisamos conservar a causa de cada minuto, incluindo o trabalho familiar
e os desligamentos.

## Decisão

1. Registrar uma conta de operador dedicada a cada unidade. Manter o
   orçamento doméstico na conta do lar. Separar oferta, aceite, turno,
   saída e liquidação. Só o aceite constitui o contrato.
2. Validar os intervalos com as regras de agenda e acesso de LAR-02.
   Aplicar capacidade funcional, cuidado e cortes de VID-03 e VID-02
   antes de enviar o intervalo efetivo ao processamento físico de ECO-02.
   Um pedido sem material disponível não atesta trabalho neste perfil.
3. Registrar uma tarifa por minuto inteiro prestado. A ajuda de integrante
   do lar do operador pode ser pactuada de graça. Em emprego remunerado
   cada intervalo efetivo gera uma obrigação, mesmo depois de demissão.
   Minutos de uma etapa anterior não voltam a integrar a remuneração.
4. Apurar a folha no fim do dia pela ordem de término do serviço e fato
   de trabalho. Pagar minutos inteiros até o saldo livre. A transferência
   do livro registra somente o valor recebido. A diferença constitui
   dívida da unidade e direito do domicílio, identificados pelo mesmo
   contrato e serviço. A apuração não emite moeda nem lança empréstimo.
5. Reproduzir os eventos em ordem canônica sobre os documentos da
   abertura. Uma referência inválida, colisão ou quantidade fora do
   formato descarta o rascunho inteiro.

## Consequências

O regime de um dia tem custos e resultados em unidades inteiras.
A tarifa por minuto e a prioridade pelo término são hipóteses locais.
Uma fração inferior à tarifa de um minuto fica no caixa e o valor
pendente continua integralmente reconhecido. A conta designada da unidade
usa o titular admitido em LAR-04. Negociação de salário, prioridade entre
credores em falência e liquidação em dias posteriores exigem novas entradas.
O diário de horas não publica a causa clínica da indisponibilidade.
O caso doméstico de LAR-06 e a produção independente de ECO-02 conservam
seus formatos.

## Verificação e reversão

Comparar caixa suficiente e insuficiente com o mesmo serviço. Conferir o
valor em aberto pelos dois lados. Repetir o episódio de saúde e verificar
os minutos no diário, na receita e na folha. Para reverter, preservar a
abertura, os termos e os direitos apurados, suspender a liquidação afetada,
identificar o primeiro turno divergente e recuperar o último registro válido.
