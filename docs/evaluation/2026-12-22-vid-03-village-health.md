# Verificação da capacidade e do cuidado

> VID-03 · 2026-12-22 · [Contrato e lista](<../engineering/village-health.md>) ·
> [ADR 0056](<../architecture/adr/0056-village-health.md>) ·
> [Cenário e reprodução](<../../eval/village/health/README.md>)

## Protocolo

Árvore de VID-03 sobre `9ed975a`, após integração da VID-02 no PR #122.
A abertura doméstica, o diário funcional, os perfis de vida e necessidades
e o cenário de cuidado usam a versão 1. A simulação sintética usa segundos
inteiros e fatos fixos. Nenhuma semente, modelo ou chamada remota participa
das decisões. A fila do Mac mini executou o teste com `--maxWorkers=1`.

O teste inicial falhou pela falta dos módulos e de três exportações da API.
Depois do primeiro verde, a reserva feita 30 segundos após o início de um
turno ainda encontrava 49 minutos disponíveis naquele turno. O teste de
regressão falhou com 49 minutos reservados e sem recusa. A projeção passou
a considerar a estadia em curso. A consulta devolveu `AGENDA_CONFLICT`
e zero minutos durante o trabalho e depois dele.

## Regressão de reserva conhecida

Na revisão `24b67ed`, um cuidado aceito antes do turno começava no
segundo 28.920 e terminava em 31.800. Os testes falharam para uma lesão
em 28.860 e para outra em 28.920. Ao iniciar o turno, a consulta trocou
os 48 minutos reservados por zero e indicou `AGENDA_CONFLICT`. A estadia
provisória ignorava a reserva quando a parada privada tinha motivo
`HEALTH`.

Após separar a duração agendada da interrupção, a reserva manteve os
48 minutos antes da admissão, durante o turno e no instante da parada.
O histórico assinalou `HEALTH` nos dois casos. No controle sem reserva
prévia, um pedido apresentado em 28.830 para atendimento em 28.920
recebeu a mesma recusa por ocupação com e sem a lesão futura. As duas
projeções inteiras coincidiram naquele instante. O Mac mini concluiu os
50 testes em cinco arquivos em 5,92 segundos, incluindo 28 de VID-03,
com pico residente de 425 MiB.

A primeira correção perdeu a marca de cuidado quando o despertador tocou
no mesmo instante da reserva. O teste que reproduziu esse caso começou o
sono em 28.800. O alarme estava marcado para 30.600, cinco minutos antes
de uma visita. A reserva ocupava esses cinco minutos. Com a correção
final, o registro de 30.600 guardou tanto o alarme como `CARE`. Os 51
testes focados passaram em 6,06 segundos, com 29 de VID-03 e pico de
425 MiB. A fila registrou no mínimo 7.239 MiB recuperáveis nessa execução.

## Restrições e perspectiva

| Controle | Esperado | Observado |
| --- | --- | --- |
| Lesão em 28.807, durante um turno iniciado em 28.800 | Encerrar o turno sem salário | Sete segundos no histórico e na agenda, sem recibo. Os cortes nos segundos 1, 6 e 7 conservaram o hash. |
| Fim do episódio em 28.920 | Recuperar no mesmo dia | Recusa em 28.919. Em 28.920 a atividade voltou a ser admitida e a jornada completa gerou 9. |
| Dois episódios sobrepostos | Manter somente a restrição vigente | O lazer continuou indisponível no segundo 60 e voltou no 180. |
| Lesão e doença apresentadas ao mesmo observador | Mesma observação sem causa | A leitura conteve apenas morador, instante e `REDUCED_ACTIVITY`. A pessoa sem atenção e o observador após a recuperação receberam `null`. |
| Consumo assistido | Preservar a exigência de estoque | A posição com dependência integral só permitiu beber após 80 minutos de cuidado. A conta perdeu uma unidade de água. |
| Comparecimento parcial e indisponibilidade do ajudante | Cortar o crédito no início da restrição | O atendimento iniciou no segundo 300 e parou no 1.200. Foram recebidos 15 minutos dos 50 reservados, com 65 pendentes. |

## Controle do atendimento

O intervalo observado começou em 28.800 e terminou em 33.600 no fim do
bloco. O estado inicial das duas pessoas teve hash `70d786473c5cd934`.
A demanda total foi de 160 minutos.

| Entrada | Esperado em minutos | Observado em minutos | Hash da projeção |
| --- | ---: | ---: | --- |
| Três pedidos locais | 80 | 80 | `42465dc03430f843` |
| Mesmos pedidos em ordem inversa | 80 | 80 | `42465dc03430f843` |
| Sem o primeiro pedido | 160 | 160 | `7aec295072b35759` |
| Teto por enumeração independente | 160 | 160 | Não se aplica |

A primeira divergência entre as duas ordens de entrada foi `null`.
Na reserva reduzida, dos 80 minutos pedidos, 50 foram reservados e
efetivamente recebidos. Ficaram 30 minutos sem atendimento. Sem comparecimento
e sem acesso do substituto, os 80 minutos ficaram pendentes. Trabalho,
trânsito e outra pessoa dependente impediram nova reserva sobre o mesmo
tempo do ajudante.

## Custo e limites

Na medição inicial o Vitest concluiu 47 testes em cinco arquivos em 15,65 segundos. Foram
25 casos funcionais, 17 de necessidades, três da API e dois dos cenários.
O pico residente foi de 520 MiB. O ESLint dos arquivos alterados passou
sem avisos. O ensaio executável mediu 20 repetições após uma observação
inicial, com média de 3,88 ms e p95 de 8,84 ms por execução do conjunto de
controles. O pico residente do ensaio foi de 146 MiB.

As regras são hipóteses funcionais do cenário. O teto usa um único bloco
completo e quatro pessoas. Os atendimentos são fatos registrados. O ensaio
não mede a probabilidade de comparecimento. Se uma restrição perder sua
saída ou revelar uma causa privada, bloquear a integração, restaurar o marco
anterior à admissão e repetir o intervalo afetado. A reversão remove a
projeção funcional e a interrupção opcional da atividade.
