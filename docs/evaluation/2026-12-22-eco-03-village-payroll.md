# ECO-03 — Horas prestadas, remuneração e atrasos em uma oficina

A execução de 22 de dezembro de 2026 partiu de `1ef2181`, com ECO-02 e
VID-03 integradas. O [contrato](<../engineering/village-payroll.md>) e o
[ADR 0062](<../architecture/adr/0062-village-payroll.md>) descrevem a
versão 1. As pessoas, as contas e os valores do
[ensaio](<../../eval/village/economy/payroll.json>) são sintéticos.

O dia zero começa para o ensaio em 28.800. A unidade 7 opera no lugar 3
com o caixa 2 da pessoa 2, ferramenta 50 e 20 kg de grão. A pessoa 0
aceita a oferta 200 no segundo 28.801. O contrato 201 prevê 2 unidades por
minuto completo. O turno 101 vai de 30.600 a 34.200. A folha fecha em
86.400. O caixa inicial da oficina é 130 e o lar 0 tem 5. A segunda
família permanece com conta própria. A chave de TEM-02 usa as palavras
4 e 8. O sorteio de prioridade só se aplica na disputa simultânea.

## Esperado e observado

Uma hora disponível permite uma moagem de 10 kg e rende 120. Uma meia
hora deixa o lote incompleto e gera metade do salário. A falta de caixa
deve preservar o valor devido. A ajuda familiar ocupa tempo sem criar
dívida. O encerramento do vínculo deve preservar o que já foi ganho.

| Variante | Segundos | Minutos | Lotes | Devido | Recebido | Em atraso |
| --- | --- | --- | --- | --- | --- | --- |
| Turno integral | 3.600 | 60 | 1 | 120 | 120 | 0 |
| Doença em 32.400 | 1.800 | 30 | 0 | 60 | 60 | 0 |
| Oficina sem dinheiro | 3.600 | 60 | 1 | 120 | 0 | 120 |
| Ajuda familiar | 3.600 | 60 | 1 | 0 | 0 | 0 |
| Demissão em 32.417 | 1.817 | 30 | 0 | 60 | 10 | 50 |
| Recuperação e retomada | 3.600 | 60 | 1 | 120 | 120 | 0 |
| Falta | 0 | 0 | 0 | 0 | 0 | 0 |

A doença liberou os 20 kg da reserva e deixou 30 minutos de progresso.
A retomada usou os mesmos 30 minutos para concluir o produto com outros
30. Cada etapa recebeu 60. Na insolvência os dois lados registraram 120,
o lar continuou com 5 e a unidade com zero. Ao retirar apenas o direito
a receber de uma cópia, o auditor detectou a diferença mesmo com o livro
de dinheiro intacto. As sete leituras originais fecharam o balanço.

`runDismissalPayroll()` no [ensaio](<../../scripts/eval/village-payroll.ts>)
devolve o fechamento integral da dispensa. O trabalho 101 e o contrato 201
identificam um único direito. A folha reconheceu 30 minutos e preservou
1.817 segundos em `activity`. O caixa de 10 pagou cinco minutos. O saldo
de 50 aparece a pagar pela conta 2 e a receber pela conta 0. O consumidor
pode cruzar o registro com o corte de VID-06 sem criar novo salário pelo
mesmo serviço. Não houve execução de sucessão neste ensaio.

## Testes e contraprovas

A primeira execução encontrou 28 falhas de função ou exportação ausente
e não carregou o módulo do ensaio. O corte em 1.817 segundos também
falhou isoladamente antes da implementação. A revisão do primeiro verde
reproduziu a perda dos 30 minutos do segundo turno por pedido de cuidado
feito em 31.500, incompatível com o turno em curso. A leitura corrigida
preservou ambos os turnos. No controle com reserva prévia, o cuidado
interrompeu o primeiro aos 30 minutos e impediu o segundo. O teste da
leitura para conciliação também falhou antes de expor o fechamento.

Com 75 das 130 unidades reservadas, a folha pagou 54 por 27 minutos,
deixou 1 livre e dívida de 66. Dois trabalhadores do cenário,
cada um com ferramenta própria, prestaram uma hora no mesmo intervalo.
O trabalho 101 recebeu 120 e o 105 recebeu 10. A conta 1 preservou o
direito a 110. O saldo da oficina terminou em zero. Um controle adicional
cancelou a perda de 3 kg prevista para depois da interrupção por doença.

O Mac mini executou os 89 testes em sete arquivos, um processo de teste
por vez. Foram 32 casos de folha, 29 de saúde, 21 de produção, três da
API e quatro dos ensaios. A fila registrou pico de 436 MiB, pelo menos
6.653 MiB recuperáveis e 10,5 segundos de execução.

## Reprodução e medição

As [instruções](<../../eval/village/economy/README.md>) reabrem cada
entrada original e uma cópia serializada com turnos e pedidos invertidos.
Só a retomada tem duas etapas. O estado final inteiro coincidiu nos sete
pares e a primeira divergência foi `null`. O hash de entrada cobre a
abertura financeira e o pedido, com suas alterações de cenário.

| Caso | Entrada | Fechamento |
| --- | --- | --- |
| Integral | `72f11d05f7f0d04c` | `277562444b1b7aad` |
| Doença | `9b2611882e9bcd9a` | `e621d0664913281b` |
| Insolvência | `11be6c4f13b29063` | `2744033f38314360` |
| Familiar | `ffeda73fea77184b` | `868c51d089013ea0` |
| Dispensa | `927da67163a28193` | `747adf6f98e24441` |
| Retomada | `ddc77ce49071e0ff` | `0f9d4e5b335202cd` |
| Falta | `ce68302d4f36311d` | `2cb3e76754a9120b` |

O Mac mini com Node 24.22.3 repetiu `observeVillagePayroll()` 20 vezes
no mesmo processo depois de um aquecimento. O relógio externo
`process.hrtime.bigint()` mediu cada ensaio completo. A comparação com
o resultado de referência ocorreu fora do intervalo medido e coincidiu
em todas as amostras. A média foi **25,57 ms** e o décimo nono tempo em
ordem crescente, **39,18 ms** (p95). O pico observado foi 152 MiB com
pelo menos 6.753 MiB recuperáveis.

| Artefato | SHA-256 |
| --- | --- |
| Executor da fila | `33edcd1f5800b4eaf518db70aa2c1306ef2532debb2c0e0cfe137d6ab87fd7d0` |
| Ensaio da medição original | `302232c7ad4d68967ffba48894527d77f87d06729a34e6319efdba7697db2a82` |
| Documento de folha | `93fd13fbfd55f229414dc4ca529bdf5043efc73137b215130fa76cfa5a0c2d83` |

## Verificação cruzada após VID-06

Com a base `8f09b58`, rodei
`npx vitest run scripts/eval/village-payroll-exit.test.ts`. Faltava o módulo
no primeiro ensaio. A nova execução junto da folha e de mortalidade passou
em 62 testes de quatro arquivos, com pico de 447 MiB e mínimo recuperável
de 6.926 MiB. O [ensaio](<../../scripts/eval/village-payroll-exit.ts>)
reabre a conta do lar e a da oficina antes do turno. Em uma trajetória
independente, um acidente encerra a atividade 101 em 32.417. VID-06 apura
a interrupção com os mesmos 1.817 segundos da dispensa de ECO-03. Antecipar
o acidente por um segundo quebra a comparação, mesmo com 30 minutos pagos
ou a pagar. A conta do lar mantém um único direito de 60 e saldo a receber
de 50. Uma ordem pessoal extra para a mesma conta retornou `INVALID_PAYMENT`.
Nenhum pagamento entrou no espólio. Esta verificação compara dois motivos
de encerramento em execuções separadas.

| Artefato após extrair a abertura | SHA-256 |
| --- | --- |
| Folha | `1992512d1d4bdbd6d908a74cbb1ceb7298e48c55f7651c7802bf2b8ff8d751bf` |
| Verificação cruzada | `92ccb4d73f0fdef2ffb70103f9f42a0349e213955cb4b0561891b172fca7a15f` |

## Limites e reversão

O perfil cobre uma folha diária com tarifa inteira. O ensaio de abertura
e inversão reconstrói a jornada inteira. A retomada se refere ao serviço
parcial de moagem. Liquidação posterior da mora, distribuição de lucro e
conciliação sucessória ficam com os consumidores. Interromper a apuração
se surgirem horas indisponíveis ou saldo sem origem. Preservar abertura,
direitos e comprovantes. Comparar o primeiro contrato e trabalho divergente,
conferir o caixa e repetir o caso afetado. Reverter o PR se necessário.
