# PSI-06 — privacidade, estabilidade e autonomia no mesmo abrigo

## Cenário e previsão

Ensaio sobre a base `1144151` com Node 24, sem modelo ou chamada de
rede no motor. O perfil, o pedido, a formação, os valores, o arquivo e a
rotina usam a versão 1. A fundação tem duas famílias sintéticas e a
chave da família é 101 e 202. A avaliação de metas não consome sorteios.
O [contrato](<../engineering/village-material-goals.md>) registrou os
pesos e a lista de testes. O [roteiro](<../../eval/village/material-goals/README.md>)
inclui os dados e os comandos.

O morador 0 ocupa o lugar 0 em aluguel. O contrato percebido cobre a
noite e oferece estabilidade 10.000, com autonomia e privacidade zero.
A pessoa recebeu oito experiências de identidade de intensidade 10.000
entre os segundos 101 e 108. Com o ideal 601, deseja mais privacidade.
No controle, o ideal 603 favorece autonomia. Comparamos alugar e dividir
o lugar 1, no mesmo horizonte de um dia e com as mesmas 20 unidades de
caixa livre. As prioridades deveriam trocar de posição, preservando o
abrigo.

## Resultados

| Entrada | Previsão | Observado |
| --- | --- | --- |
| Aluguel ou divisão no segundo 86.400 | Inverter a ordem ao trocar apenas o ideal | Privacidade produziu 9.198 para alugar e 2.000 para dividir. Autonomia produziu 2.000 e 9.198. A carência de abrigo permaneceu zero. |
| Recibo de aluguel após o primeiro fechamento | Exigir comprovação da qualidade e do vínculo pretendidos | A meta aberta no primeiro dia ficou satisfeita pelo alias 14 no segundo 86.460, visível no fechamento de 172.800. Uma ocupação própria ou privacidade insuficiente não bastaram no controle. |
| Padrão de um vizinho de 1.000 para 10.000, sem contato com 0 | Nenhuma diferença nas prioridades | As duas projeções completas foram idênticas por hash. Aumentar o saldo da outra família de 130 para 1.000.000 também preservou o resultado. No controle de contato, um conhecido de padrão 9.000 e uma melhoria de 1.000 para 8.000 renderam 1.400 pontos de prestígio. |
| Casa segura com receio de despejo de 7.000 | Conservar a cobertura de abrigo | Só a segurança de permanência melhorou na compra comparável, com 1.400 pontos. Sem receio e sem outra melhoria o benefício foi zero. |
| Sair de uma casa com privacidade e autonomia zero | Distinguir perda de abrigo e de estabilidade de um ganho de autonomia | A saída sem destino custou 10.000 pontos de abrigo e 2.000 de estabilidade e somou 2.000 de autonomia. Uma saída para o aluguel conhecido com mais privacidade ganhou 2.000 pontos e exigiu o destino certo. |
| Oito experiências de apego | Preservar apego na compra do mesmo lugar e dar peso à posse de um bem desejado | Mudar de casa custou 8.998 pontos de apego. No caso do anel, a utilidade de 700 pesou 350, com total de 9.348. A posse do anel zerou os dois ganhos adicionais. |
| Salário de 9 diferido, aluguel de 25 | Esperar a liquidação efetiva | A meta foi adiada com caixa 20. Ficou aberta com caixa 29 no fechamento seguinte, mantendo a mesma origem. |
| Reservar 18 de um saldo de 20 e tentar alugar por 5 | Comparar com o caixa livre | O valor de fechamento continuou 20, o reservado foi 18 e o disponível caiu para 2. A meta ficou em `DEFERRED` por `FUNDS`. |
| Crédito disponível de 10 sobre caixa 20 | Distinguir validade no instante de decisão | Uma proposta de 25 ficou aberta com a linha válida. A linha vencida exatamente na abertura ficou fora do orçamento. |
| Mudança de 40.000 segundos com trânsito e duas estadias | Exigir uma janela contínua | O maior intervalo de 36.400 segundos foi insuficiente. A meta ficou adiada por `TIME`. |

### Reprodução

A primeira leitura terminou em 86.400 e a segunda em 172.800, os
fechamentos solicitados. Na segunda execução, a formação e o livro
foram reconstruídos, com arquivo e pedido reabertos em JSON. Os hashes
abrangem a projeção pessoal de cada fechamento. A primeira divergência
ficou nula nos dois cortes.

| Instante | Leitura direta | Reabertura |
| --- | --- | --- |
| 86.400 | `9e0d5ce369035491` | `9e0d5ce369035491` |
| 172.800 | `44b540037e5ccc47` | `44b540037e5ccc47` |

```bash
npx vitest run --project engine src/village/material-goals.test.ts packages/engine/src/index.test.ts --project scripts scripts/eval/village-material-goals.test.ts src/village/values.test.ts src/village/routines.test.ts src/village/ledger.test.ts src/village/visits.test.ts scripts/eval/village-values.test.ts scripts/eval/village-routines.test.ts scripts/eval/village-ledgers.test.ts --maxWorkers=1
node scripts/eval/village-material-goals.ts
```

### Testes e custo observado

O primeiro vermelho apontou a ausência dos módulos e da operação pública.
Com a leitura mínima de PSI-05 e do demonstrativo, 14 dos 18 testes
falharam. O cenário de trânsito precisou de uma estadia na origem antes
da viagem. O cálculo manual da saída omitia os 2.000 pontos de perda de
estabilidade previstos no perfil. A expectativa passou a conferir cada
parcela em separado.

Na revisão do orçamento, o teste reproduziu `OPEN` com caixa 20 para a
proposta de 5 após a reserva de 18. A correção passou a conferir a
autoridade sobre a conta e a subtrair reservas no livro fechado. Outros
controles falharam com referência social recebida depois da satisfação,
utilidade já atendida, quantia fora do perfil e destino declarado na
saída. Todos passaram após os ajustes.

A execução de dez arquivos no Mac mini passou em 120 testes com
`--maxWorkers=1`. O pico foi de 440 MiB e chegou a 451 MiB ao incluir
a alteração do saldo da outra família. Na medição de referência, o
comando do ensaio repetiu todo
o roteiro vinte vezes após a referência. A média foi de 27,29 ms e o
p95 de 38,83 ms, com pico de 222 MiB no processo. O relógio da máquina
fica fora das projeções. A amostra é dirigida e serve para conferir a
reprodução e o custo técnico.

## Limites e reversão

Os valores são sintéticos. A aferição de disponibilidade de crédito vale
no instante de abertura. Uma ação futura precisa confirmar preço, prazo,
autoridade e recursos antes de assumir compromisso. O ensaio não decide
uso simultâneo da conta familiar nem comprova direitos reais sobre o
imóvel. Para reverter, conservar entradas, livros e o primeiro corte
divergente, retomar a revisão anterior e remover a projeção com sua
exportação interna da validação de rotina. Consulte o
[ADR 0068](<../architecture/adr/0068-village-material-goals.md>).
