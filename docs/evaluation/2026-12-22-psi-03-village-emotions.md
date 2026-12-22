# PSI-03 — recuperação, privacidade e controle de justiça

## Perfil e previsão

O [ensaio](<../../eval/village/emotions/README.md>) executa o perfil 1 de
[PSI-03](<../engineering/village-emotions.md>) sobre a base `c77f542`.
A entrada de [VID-02](<../engineering/village-needs.md>) traz o corpo e os recursos da
fundação. A sede inicial de 2.500 permite três horas de descanso. O episódio
de [PSI-01](<../engineering/village-episodes.md>) contém uma percepção direta de uma ameaça
com importância 8.000. O perfil de base de medo é 1.000. Com as curvas do
[ADR 0057](<../architecture/adr/0057-village-emotions.md>), a previsão era
alcançar 5.000 de medo após três horas de sono, sem efeito da leitura
intermediária. O arquivo, as impressões, as avaliações e a continuação de
emoções são v1. O caso é sintético, com Node 24, sem IA ou rede no motor.

## Resultados observados

| Entrada | Esperado | Observado |
| --- | --- | --- |
| Medo antes de dormir | Uma meia-vida durante 10.800 s de sono | Medo 9.000 em 28.800 s e 5.000 em 39.600 s. A expressão inicial indicou tensão. |
| Mesma ameaça em espera | 5.000 em 6 h e 3.000 em 12 h | Ambos os valores coincidiram. A pressão foi 2.828 após 12 h. |
| Sono previsto de uma hora com sede inicial 7.499 | A sede corta o sono no segundo 10 | O corpo registrou a interrupção em 28.810 s e a curva acumulou 40 unidades de meio segundo efetivo. |
| Uma hora de trabalho e uma de descanso, com cortes internos | Mesma idade efetiva no avanço inteiro e no fracionado | A curva reteve a origem 28.800 e idade 18.000. O cansaço terminou em 400 nos dois casos. |
| Ofensa relatada por 2 em um grupo de três | Um único vínculo pessoal e pista sem detalhes privados | Raiva 8.000, pressão 4.000 e causa pessoal 2. A única pista foi `TENSE`. Ocultar a fonte e trocar o informante entre 1 e 2 produziu estados privados idênticos. |
| Segunda ofensa após 3 h de recuperação | Nova referência para a raiva e sobrecarga reversível | Raiva 10.000 e pressão 9.585. A pista foi `MARKED`. Após mais 12 h, a raiva caiu para 2.500 e a pressão ficou abaixo de 7.500. |
| Duas ameaças intensas simultâneas e espera sintética de 14 dias | Desaparecimento da sobrecarga mesmo no teto | A pressão voltou de 10.000 a zero e o medo de 10.000 à base de 1.000. O controle isolado inicia os déficits corporais já acima do limiar para evitar novos cruzamentos. |

## Retomada e controles

Reconstituímos o estado do corpo pelas entradas originais até 32.707 s e
validamos a continuação emocional gravada em JSON nesse corte. O hash
canônico cobre o corpo e a continuação juntos. As duas execuções encerraram
no fim do sono com igualdade dos corpos e das curvas. Nenhum corte
verificado apresentou divergência.

| Marco | Hash de referência | Hash reconstruído |
| --- | --- | --- |
| Abertura após a ameaça | `9bfa8f53234ce981` | Inicial comum |
| Corte de 32.707 s | `9b99c4fbf60acd7e` | `9b99c4fbf60acd7e` |
| Final de 39.600 s | `505a055e37adafea` | `505a055e37adafea` |

O controle independente usa as sementes 11 e 23 na conversa e o déficit
inicial de justiça 1.000. A vila transportou 43.200 segundos da primeira
janela para a segunda. No legado, as funções `endSlice` e `createSlice`
mantiveram a regra de dias completos por intervalo.

| Regra | 24 horas | 12 h mais 12 h |
| --- | ---: | ---: |
| Vila | 900 | 900 |
| Legado | 900 | 1.000 |

## Testes e custo

O primeiro vermelho detectou os módulos ausentes e a lista pública
incompleta. Com a interface mínima, 15 de 18 testes falharam. A primeira
implementação passou nos 51 testes com as dependências. Os casos adicionais
reproduziram a aceitação de uma idade zerada após a passagem de tempo e a
falta da verificação do prefixo salvo.

Duas execuções intermediárias dos 53 testes em seis arquivos levaram
6,07 s e 6,36 s no Vitest, com picos externos de 407 e 419 MiB no Mac mini.
A média foi 6,215 s e o p95 empírico por posto superior foi 6,36 s.
O processo do ensaio levou 1,1 s. A duração curta limita a amostragem de
memória desse processo. As medidas descrevem a suíte focada com um worker
e não permitem estimar o custo de uma campanha longa.

Outra regressão reproduziu a aceitação de pressão atribuída a um sinal
de tédio sem efeito sobre ela. Após a correção e a redução da leitura aos
intervalos novos, os 54 testes passaram em 6,29 s com pico de 413 MiB. A
suíte inclui 16 casos de emoções, 3 da API pública, 2 do ensaio e os
controles de memória e necessidades. A verificação de tipos assinalou
a diferença entre o instante de vida e o número usado para percorrer os
intervalos. Após tipar o contador em segundos, as três configurações do
motor passaram. ESLint e Prettier conferiram os arquivos TypeScript e o
ensaio repetiu os hashes acima.

Na revisão da restauração, o recibo 1 em 28.800 s explicava medo e
pressão pela mesma ameaça de fonte desconhecida. Em duas cópias separadas,
mudamos só o sinal da pressão para `OFFENSE` ou só a fonte para a pessoa 2.
Em outra cópia, reaproveitamos o recibo para atribuir uma ofensa à raiva.
Antes do ajuste, a restauração aceitou as três combinações contraditórias
e os outros 16 testes de emoções passaram.
Após conferir a consistência entre curvas, as três cópias receberam
`INVALID_EMOTION_STATE`. Os 57 testes dos seis arquivos passaram em
5,97 s com pico de 424 MiB. O lint e as três configurações de tipos
do motor passaram também.

## Reprodução, limites e reversão

Execute na raiz com as dependências instaladas.

```bash
npx vitest run --project engine --project scripts src/village/emotions.test.ts src/index.test.ts scripts/eval/village-emotions.test.ts src/village/episodes.test.ts src/village/needs.test.ts scripts/eval/village-needs.test.ts --maxWorkers=1
node scripts/eval/village-emotions.ts
npm run typecheck --workspace @ai-fantasy/engine
```

O tempo efetivo e os limiares são hipóteses sintéticas. Cabe ao coordenador
autorizar observadores e guardar o conjunto de entradas que corresponde
à revisão. O ensaio não toma decisões de planejamento. Para reverter, retire
as novas operações e preserve os documentos, recibos e a última revisão
validada. A transição das campanhas antigas não foi modificada.
