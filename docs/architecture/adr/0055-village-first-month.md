# 0055. Verificar o primeiro mês por intervenções independentes

**Estado** — Proposto em 22 de dezembro de 2026 em [LAR-07](<../../../ROADMAP.md#lar-07>).

## Contexto

Um pagamento pode chegar um segundo depois do combinado e uma afirmação
pode ser corrigida diante de uma só pessoa. Ao fim do mês dois saldos
iguais podem esconder histórias diferentes. Precisamos explicar cada
diferença e verificar se uma interrupção, uma consulta ou uma retomada
também alterariam essa história.

## Decisão

Manter um [caso executável](<../../../eval/village/first-month/README.md>) fora
do motor. O executor oferece compromissos e fornece as intervenções. As
portas de rotina, razão, direitos e encontro do motor resolvem os efeitos.
Os 30 dias têm segundos inteiros. Uma grade independente e a fila de TEM-03
precisam emitir os mesmos lotes. Cada lote tem uma única publicação.

Fixar um prefixo comum em ARQ-04 antes do salário. O último lote do dia 15
publica um bloco com as ordens pendentes e o histórico. Na restauração,
validar versão, raiz, corte e igualdade exata com a reexecução do prefixo
pela fila na ordem inversa. Usar o sufixo da cópia reaberta. A intervenção
sobre a entrega da correção é uma entrada posterior do experimento.

Comparar os valores completos entre variantes equivalentes, inclusive a
próxima escolha. Reter só uma execução de referência por par de intervenções.
O [protocolo E1](<../../engineering/village-first-month.md>) separa as escolhas
livres da série dirigida e a chave da ordenação das escolhas dos moradores.

## Consequências e reversão

A reexecução custa trabalho adicional, mensurado em separado. Permite
verificar o arquivo sem conceder autoridade a um resumo. A simulação não
precisa de leitor, narrador ou inferência. Uma fundação permite rastrear
causas, sem estimar a frequência de uma conduta. A renegociação contratual
fica com ECO-06. O controle de crença ampliado é de PSI-02.

Se um desvio persistir, guardar cenário, versão, ordem e último corte
confiável. Reverter por PR o ensaio e a referência juntos. O caso não
migra campanhas nem altera o formato de sessões anteriores.
