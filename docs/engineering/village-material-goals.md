# Metas privadas de moradia e posses

PSI-06 projeta desejos a partir do que a pessoa recebeu. O perfil 1 é
uma hipótese sintética de [R06](<../studies/AI-Fantasy-Pesquisa.md#r06--quando-uma-necessidade-deve-ceder-a-outra>)
com a leitura individual de [R07](<../studies/AI-Fantasy-Pesquisa.md#r07--o-que-a-pessoa-sabe-e-o-que-a-leva-a-agir>).
A operação usa [valores pessoais](<village-values.md>) e a conta fechada
pelas [rotinas](<village-routines.md>). A família pode discordar dentro
do mesmo abrigo. O resultado é privado e não executa mudança, compra,
previsão, pagamento ou reserva.

## Hipóteses registradas antes dos testes

Cada dimensão tem um peso persistente e uma carência no corte. Os
pontos de uma meta são a soma das diferenças de carência ponderadas
por dimensão, com sinal e truncamento em direção a zero em cada parcela.
A escala é de 0 a 10.000 pontos-base por dimensão. Uma perda pode deixar
a soma negativa. A espera explícita mantém a situação atual, com zero
pontos, zero segundos e zero unidades monetárias de desembolso adicional.

| Motivo | Carência atual ou condicional | Peso |
| --- | --- | --- |
| Abrigo | 10.000 se a pessoa está sem teto. Aluguel, divisão e ocupação própria cobrem a mesma noite uma vez. | 10.000 |
| Privacidade | 10.000 menos a privacidade percebida | Preferência pessoal pelo ideal 601 |
| Estabilidade | Maior entre receio de despejo e 10.000 menos a segurança percebida da permanência | Preferência pelo ideal 602 |
| Autonomia | 10.000 menos a liberdade percebida de uso | Preferência pelo ideal 603 |
| Prestígio | Parte positiva da diferença entre o padrão de uma referência percebida e o padrão do lugar | Preferência pelo ideal 604 |
| Apego | 10.000 menos o apego ao lugar ocupado ou ao bem em uso | 10.000 |
| Utilidade de uma posse | Utilidade percebida do objeto que ainda falta à pessoa | 5.000 mais metade da identidade pessoal com o objeto |

Cada preferência pelos ideais parte de 2.000 e soma 80% da identidade
duradoura de PSI-05 com aquele ideal. A base e os pesos são hipóteses
para produzir contrastes no piloto. A cotação de um bem e o patrimônio
dos vizinhos ficam fora desses pesos. A comparação usa a última referência
identificada, com padrão zero na ausência dela.

As condições pessoais de compra, aluguel e divisão descrevem o abrigo
que a pessoa deseja, incluindo privacidade, permanência, autonomia e
prestígio. A compra do lugar atual conserva o apego. Não há prêmio de
título. Sair da casa sem destino conhecido encerra a ocupação, perde o abrigo
atual e devolve a autonomia de uso ao teto da escala no controle. Se
houver um destino declarado para a saída, o motor usa as condições
desejadas naquele outro lugar. A aquisição de um
objeto afeta apenas os motivos de posse. O ganho é condicional à meta.
Uma proposta sem melhoria permanece registrada.

No fechamento de um dia com 86.400 segundos, comparar cada custo com o
saldo de caixa livre após reservas, o crédito pessoal autorizado ainda válido e a
maior janela contínua de tempo livre conhecida para o dia seguinte.
A mesma conta, o mesmo calendário e o mesmo horizonte valem para todas
as alternativas. Separar moeda, segundos e pontos. A falta de acesso
adia a meta e conserva a causa.

## Lista de testes anterior à implementação

1. Usar o mesmo aluguel em duas histórias de identidade. Inverter a
   prioridade relativa de privacidade e autonomia. Aliviar a carência
   atual sem apagar a preferência.
2. Comparar o abrigo seguro com e sem medo de despejo. Verificar que
   comprar a mesma casa sem melhoria não cria abrigo adicional nem
   altera o apego. Avaliar um aluguel mais estável.
3. Manter a família abrigada com privacidade baixa. Comparar comprar,
   alugar, dividir, sair e esperar. Verificar o custo e o efeito
   próprio de cada dimensão.
4. Tornar rico um vizinho fora do campo percebido. Exigir a mesma
   projeção e o mesmo hash. Tornar o padrão visível e conferir a
   comparação com a pessoa conhecida, sem ler seu saldo.
5. Preservar o apego como custo ao sair e como benefício ao passar a
   usar um bem desejado. Exigir prova pessoal de posse do objeto certo.
6. Confrontar falta de caixa, crédito vigente ou vencido e tempo
   fragmentado por compromissos e trânsito. O salário diferido não
   financia a compra antes do recebimento.
7. Exigir depois da origem um recibo pessoal com o lugar, vínculo e
   qualidades exigidos para a satisfação. Recusar equivalência entre
   alugar e comprar. Preservar o primeiro encerramento, inclusive a
   desistência explícita.
8. Rejeitar documento inválido, recibo oculto, alias reaproveitado,
   combinação indevida de oferta e características, erro de pessoa ou
   de data. Conferir ordem canônica e isolamento de observações futuras.
9. Reconstituir a projeção e o encerramento a partir de JSON e confrontar
   hashes com a leitura direta. Repetir o cenário por comando e medir
   custo de execução e primeira divergência.
10. Confirmar que uma reserva de 18 das 20 unidades impede usar 5 em
    aluguel. Rejeitar titular, moeda ou saldo incompatíveis com o livro.
11. Preservar a primeira satisfação quando a referência de prestígio só
    chega mais tarde. Anular a carência de uso após receber o objeto.
12. Recusar quantias fora do perfil inteiro e sinais anteriores à vida
    conhecida da pessoa.
13. Verificar que desejar sair para uma casa conhecida pode ter ganho
    positivo. Exigir o destino certo para concluir essa mudança.

## Catálogo local de sinais da versão 1

Cada entrada indica instante e alias pessoal de uma notícia de ARQ-01.
O campo `FLAG` identifica o sentido na tabela. Os demais valores devem
ter o mesmo sujeito percebido. Um marcador de lugar exige `PLACE`, uma
pessoa conhecida exige `RESIDENT` distinto do próprio observador e o
restante identifica o próprio evento. As marcas de condição pessoal e
de encerramento exigem percepção direta. A referência pode chegar por
um relato autorizado sobre alguém identificado.

| Código | Sujeito e conteúdo |
| --- | --- |
| 610, 611, 612 | Moradia atual em aluguel, divisão ou ocupação própria. `VALUE` mede privacidade, `TERM` autonomia, `AMOUNT` estabilidade e `COUNT` prestígio do lugar. |
| 613 | Pessoa sem abrigo. Os quatro sinais da residência ficam em zero. |
| 620, 621, 622 | Condições desejadas de aluguel, divisão ou compra. Os quatro campos usam a mesma escala da moradia atual. Esses sinais descrevem um alvo e jamais comprovam o alcance. |
| 630 a 634 | Propostas de alugar, dividir, comprar, sair ou adquirir um objeto. `COUNT` indica a moeda, `AMOUNT` o desembolso e `VALUE` os segundos. Para o objeto, `TERM` identifica o bem. |
| 641 | Receio de despejo do lugar em `VALUE`. Uma nova observação da moradia substitui o receio anterior. |
| 642 | Padrão percebido de um conhecido em `VALUE`. |
| 643 | Objeto em `TERM` e posse observada em `VALUE`, 0 ou 1. |
| 644 | Desistência da meta indicada pelo alias em `TERM`, com motivo inteiro positivo em `VALUE`. |
| 645 | Crédito disponível em `AMOUNT` para a moeda `COUNT`, com validade até o instante exclusivo em `TERM`. |

## Contrato de execução

`villageMaterialGoalsAt(context, request, at)` devolve um resultado com a
projeção de uma pessoa. O contexto contém `foundation`, o arquivo
`archive`, a formação `formation` e o fechamento `routine` de LAR-06.
O corte é o instante exclusivo de fim do dia do demonstrativo. O pedido
estrito v1 contém o morador, o diário `values` de PSI-05, a lista
`signals` de referências pessoais e as propostas em `offers`. O campo
`alias` identifica a cópia local recebida em `at`. Em compras, aluguéis
e divisões, `features` identifica a cópia com as condições do mesmo lugar,
modalidade e instante. Na saída, o campo pode indicar a nova moradia
desejada em outro lugar ou ficar nulo. Para um objeto é sempre nulo.

O motor reabre as cópias na projeção de quem as recebeu e no instante
de recebimento. Uma experiência, observação, cotação ou descrição de
condições usa seu próprio alias. As listas podem vir em qualquer ordem.
O motor ordena por instante e alias e usa somente o prefixo disponível.
Uma proposta pressupõe observação da moradia, inclusive a falta de
abrigo. Sair pressupõe ocupar a casa indicada. Adquirir um objeto
pressupõe registro da ausência daquele bem.

### Recursos e revisão

O cadastro e o livro são os que sustentaram a rotina. A verificação de
LAR-06 confirma a pessoa, a titularidade individual ou familiar, a moeda
e a validade dos registros. O demonstrativo precisa fechar no saldo
da conta. O campo `cash` é o saldo dessa conta naquela moeda menos as
reservas vigentes. O campo `reserved` expõe a parcela comprometida.
Um salário a receber entra só no fechamento em que foi pago.

O crédito é uma declaração de disponibilidade **na abertura da janela**.
Uma linha que expira exatamente no corte fica fora da conta. Uma linha
que vence durante a janela pode tornar uma meta acessível no corte.
Uma compra posterior exige nova verificação no instante da contratação.
Este perfil não promete financiamento até o fim do dia. A comparação
usa a última declaração pessoal, sem acumular renovações.

A maior janela de tempo livre considera apenas os trânsitos e estadias
do próprio residente já registrados para o intervalo semiaberto que vai
do corte ao próximo fechamento. Uma reunião já requer uma estadia.
O consumidor de planejamento continua responsável pela competição
entre projetos e pela admissão de ações. Nenhuma projeção compromete
tempo ou dinheiro.

### Motivos e estados

A projeção contém a situação atual, a última referência pessoal de
comparação, o receio ainda aplicável ao lugar, a carência e o peso por
dimensão. A referência é uma impressão do padrão de vida de alguém
identificado, sem consulta ao patrimônio dessa pessoa ou da vizinhança.
O consumidor deve manter a projeção privada.

Cada opção preserva a modalidade, o alvo, o custo, a origem e o alívio
condicional por dimensão. O alias da proposta identifica a meta na
revisão. `origin.home` é o alias da moradia conhecida naquele momento.
`target` é o lugar ou objeto. O instante, o vínculo e os sinais de cada
proposta permitem reavaliá-la mesmo após mudança de atividade.

| Estado | Quando se aplica |
| --- | --- |
| `OPEN` | A alternativa melhora a situação e passa pelos controles de acesso no corte. |
| `DEFERRED` | Faltam recursos (`FUNDS`), tempo contínuo (`TIME`) ou ganho positivo (`NO_GAIN`), nessa ordem. O próximo fechamento é a data de revisão. |
| `SATISFIED` | Há observação pessoal posterior com o lugar e o vínculo pretendidos e cada qualidade no mínimo exigido. Prestígio conta até o padrão da referência percebida naquele momento. Na saída sem destino basta deixar a casa indicada. Para adquirir é preciso provar a posse daquele objeto. |
| `ABANDONED` | O próprio morador registrou uma desistência posterior com motivo ligado à proposta. |

O primeiro encerramento em ordem de instante e alias conserva o recibo,
zera a prioridade acionável e dispensa nova revisão dessa meta. Conhecer
um vizinho mais tarde, deixar o imóvel ou vender o objeto não reabre a
meta anterior. O custo, os pesos e as parcelas continuam auditáveis.
Satisfação pessoal não altera os direitos de [LAR-05](<village-rights.md>).
Um aluguel pode cobrir a noite sem transferir o título.

A saída é reconstruída dos registros autorizados do motor. O coordenador
conserva a revisão de arquivo a que os aliases pertencem, a formação e o
livro correspondente. Mortalidade, divisão efetiva de recursos entre
familiares e conflitos de agenda exigem integração posterior. Consulte o
[ADR 0068](<../architecture/adr/0068-village-material-goals.md>), o
[ensaio](<../../eval/village/material-goals/README.md>), a
[medição](<../evaluation/2026-12-22-psi-06-village-material-goals.md>)
e o [backlog](<test-backlog.md>).
