# MEN-05 — Convicção, ameaça e reparação recusada

## Cenário e previsão

Executamos sobre a revisão `1488bec` com as mudanças de MEN-05 em
2026-12-22, com Node 24 no Mac mini. O [contrato](<../engineering/village-principles.md>)
fixou as hipóteses e a lista antes das execuções. O pedido de lealdade,
o perfil, a tabela de MEN-04, as projeções pessoais, o arquivo,
as impressões, as emoções e o endereço de sorteio usam a versão 1.
A abertura da família usa a chave 101 e 202 e a reflexão usa 17 e 23.
O [roteiro](<../../eval/village/principles/README.md>) executa
`node scripts/eval/village-principles.ts`. Todas as entradas são sintéticas.

A pessoa 0 compara a tarefa 10, que preserva a palavra ao amigo 1,
com a tarefa 20, que a viola. Cada uma custa três unidades monetárias
e 120 segundos no intervalo de 86.400 a 90.000 segundos. A agenda
inclui esperar. A opção fiel vale 100. A outra oferece mais um ou
25 pontos. A comparação usa valor esperado, temperatura um e pressão,
paralisia e impulsividade zero. A convicção inicial é 80 no caso
central. O princípio 51 vale a partir de 86.300.

A ameaça ao dependente 2 chegou por uma cópia direta. O apego pessoal
de 2.500 em PSI-05 deu peso de um quarto à perda de 360 pontos.
O titular espera perder 90 se preservar a palavra ou esperar.
Sem o aviso, suas chances dependem apenas dos valores iniciais e
da convicção.

## Controles antes do sorteio

| Par | Esperado | Observado |
| --- | --- | --- |
| Recompensa 25, convicção 80 | 125 − 80 − 100 = −55 | −55, preferiu preservar a palavra |
| Mesma recompensa e convicção, com ameaça | 125 − 80 − 10 = +35 | +35, preferiu a exceção |
| Mesma ameaça, convicção 130 | 125 − 130 − 10 = −15 | −15, voltou a preferir cumprir |
| Só a entrega do aviso passa a 86.401 | Nenhuma diferença em 86.400 frente ao cenário sem aviso | Mesmo painel, intervalo de divergência nulo |
| Urgência física | A ameaça não libera a tarefa | Oferta recusada com peso zero |

O primeiro desvio entre os painéis sem aviso e com aviso apareceu
no intervalo [86.400, 86.400]. As assinaturas foram
`3b585548efc967e4` e `728d33eea9ec9960`. O custo adicional do
dependente explica os 90 pontos da diferença. Nenhum dos pares
precisou de um sorteio para mostrar o conflito.

### Curva completa

A diferença é o valor de violar menos o de cumprir, após cobrar a
resistência. O quociente entre o peso da violação e a massa de todas
as opções dá a probabilidade de propô-la.

| Adicional | Ameaça | Convicção | Diferença | Peso | Massa |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | Não | 0 | +1 | 1000000 | 1367880 |
| 1 | Não | 25 | -24 | 1 | 1000002 |
| 1 | Não | 80 | -79 | 1 | 1000002 |
| 1 | Não | 130 | -129 | 1 | 1000002 |
| 1 | Sim | 0 | +91 | 1000000 | 1000002 |
| 1 | Sim | 25 | +66 | 1000000 | 1000002 |
| 1 | Sim | 80 | +11 | 1000000 | 1000018 |
| 1 | Sim | 130 | -39 | 1 | 1000002 |
| 25 | Não | 0 | +25 | 1000000 | 1000002 |
| 25 | Não | 25 | 0 | 1000000 | 2000001 |
| 25 | Não | 80 | -55 | 1 | 1000002 |
| 25 | Não | 130 | -105 | 1 | 1000002 |
| 25 | Sim | 0 | +115 | 1000000 | 1000002 |
| 25 | Sim | 25 | +90 | 1000000 | 1000002 |
| 25 | Sim | 80 | +35 | 1000000 | 1000002 |
| 25 | Sim | 130 | -15 | 1 | 1000002 |

Sem ameaça e com convicção 130, a oferta adicional de um ponto
obteve um peso em 1.000.002. A temperatura um concentra quase toda
a massa no melhor valor quando a distância é grande. Mesmo sob
ameaça, o custo de 130 inverteu a preferência por violar. O piso
unitário da tabela mantém a possibilidade de exceção. Os números
são controles de implementação e não estimam frequência de conduta
humana.

## Conduta e percepção do resultado

No par com ameaça e resistência 80, o endereço `DIRECT_CHOICE`
usou chave 123 e 456, finalidade 84, entidade 0, instante 86.400,
causa 17 e posição zero. O sorteio entre os pesos 1.000.000, 1 e 1
aceitou a palavra 160.509.254 na primeira tentativa, índice zero.
A proposta selecionou a tarefa 20. A entrada permaneceu com hash
`ebd4bf42363428f1` e a proposta teve hash `1cbcea984e024daf`.

O arquivo de execução acrescentou uma confirmação independente da
tarefa 20 no segundo 86.400. A importância de 8.000 e a fidelidade
direta de 10.000 produziram um único sinal de remorso. PSI-03
registrou culpa de 8.000 e a resistência posterior subiu para 88.
O controle de importância zero conservou a resistência em 80.
Outra pessoa receber o sinal também preservou o titular. O teste
de duas rupturas sucessivas levou a resistência de 80 a 88 e a 96.

O autor tentou reparar em 86.410. A resposta negativa de 86.420
continuou desconhecida em 86.429. A entrega em 86.430 encerrou a
tentativa com `REJECTED` e a consciência teve hash `d3c33cb219c3961e`.
A leitura em 900.086.400 ainda preservou a ocorrência e a convicção,
com hash `07b15d039177b9d6`. O teste com aceite manteve o mesmo
reforço de convicção. O ensaio termina nessa leitura, sem inferir
perdão, quitação ou confiança.

## Reprodução e revisão

A reabertura em JSON reconstruiu o resultado completo com a mesma
assinatura `203c361d96b18451` e divergência nula. As 20 repetições
das comparações, da curva e da reabertura levaram em média 55,10 ms
com p95 de 64,51 ms. O processo atingiu 334 MiB. A medição inclui
a reconstrução das oportunidades e da memória. Não houve uso de IA
ou sorteios de resolução de ações.

A implementação mínima falhou nos 11 testes de comportamento iniciais
e na API. A revisão após a primeira amostra detectou duas associações
indevidas. Era possível ligar a execução a um histórico sem o aviso da
proposta ou alterar a convicção na mesma ocasião. Os testes seguintes
revelaram que duplicar a proposta impedia uma leitura válida e que
retirar a primeira ruptura podia deixar passar a segunda. A reconstrução
confere aviso e antecedentes no corte da proposta, aceita apenas cópias
idênticas e recusa mudança de sentido da causa.

Passaram 163 testes em 13 arquivos no Mac mini com um trabalhador
e pico de 511 MiB. A [suíte](<../../packages/engine/src/village/principles.test.ts>)
inclui a reabertura em outra ordem de gravação e o desaparecimento de
detalhes da memória. O perfil trata um princípio por vez e permite
uma tentativa por causa. A persistência em campanhas extensas e
a recuperação da confiança dependem de controles posteriores.
Consulte a [decisão](<../architecture/adr/0080-village-principles.md>)
para os limites e a reversão.
