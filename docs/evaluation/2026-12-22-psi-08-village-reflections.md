# PSI-08 — reflexão privada e tempo ocupado

## Ensaio e previsão

O [ensaio](<../../eval/village/reflections/README.md>) usa Node 24
sobre a revisão de partida `d88e5de`. O [contrato e a lista de testes](<../engineering/village-reflections.md>)
fixaram o perfil sintético antes da medição. Os arquivos, as alegações,
as emoções, o corpo e o relógio de reflexão usam a versão 1. A chave
`low = 17` e `high = 23` alimenta os sorteios no domínio
`PRIVATE_SEARCH`, propósito 80. A pessoa 0 recebeu de 1 uma versão única
sobre a proposição 7. Nenhuma consulta exige IA, rede ou fala.

A experiência começa às oito horas do primeiro dia. A espera longa com
déficits já acima dos limiares isola o agendamento de PSI-08 das decisões
urgentes. A saliência 10.000, pendência aberta, pressão zero e perfil
`RUMINATIVE` mantêm a taxa de 12.500 até o fim do quinto dia. A previsão
era atingir a cota de duas reflexões em cada dia, preservar uma fonte e
usar 600 segundos. O braço escolhido usa a mesma abertura com uma escolha
pessoal no segundo 28.800.

## Observações

| Caso | Previsão | Resultado |
| --- | --- | --- |
| Uma lembrança escolhida e outra espontânea | A escolha pode antecipar a recordação | A escolha começou em 28.800 e o impulso espontâneo em 29.213. O primeiro minuto terminou sem mudança. |
| Arrependimento durante o turno | Conservar o salário e adiar a reflexão | O pedido veio em `WORK`. A operação 23 ocorreu em 32.400, com zero segundos de reflexão no turno. O minuto livre ocupou 32.400 a 32.460. |
| Dez retornos ao boato de 1 | Preservar arquivo, voto e única contribuição | As dez consultas terminaram sem mudança. O voto de 0 e o hash do arquivo permaneceram iguais. A consulta de 2 indicou ausência de evidência. |
| Dois temas em disputa | Um minuto de cada vez e uma única cota diária | Os pedidos escolhidos iniciaram em 28.800 e 29.460. A terceira oportunidade aguardou 86.400. A ordem de entrada invertida preservou a agenda. |
| Trânsito e visita agendada | Esperar o término da visita | Primeiro minuto em 32.700 a 32.760. No controle de urgência, a sede interrompeu a espera em 28.810 sem antecipar custo. |
| Ecos e correção | Permitir uma revisão apenas com a versão conhecida | O eco de 1 preservou a versão 1 e o contador 2. A correção elevou a versão para 2 com uma fonte e contador 1. |
| Retratação e nova origem | Suspender o tema sem apoio e admitir outra fonte legítima | Sem novo apoio houve só um minuto. Com nova entrega de 2 a versão 2 apareceu no segundo minuto. |
| Freio de repetição e pressão | Diferenciar estilo, descanso e resolução | A pressão de 4.000 elevou a taxa de 12.500 a 14.500. Sem pressão, a taxa comum após o retorno foi de 6.250. Dormir encerrou a sustentação e resolver a pendência deixou a taxa em 5.000. |

Os dez inícios aconteceram em 29.213, 30.820, 86.400, 87.462, 172.800,
175.611, 259.200, 261.850, 345.600 e 346.260 segundos. O menor intervalo
entre o fim de uma reflexão e o início da próxima foi de 600 segundos.
Houve **600 segundos de espera usados pela reflexão**. A soma das diferenças
entre pedido e início dos dez minutos foi de 300.178 segundos, incluindo
o tempo adiado pela cota. A próxima verificação ficou em 432.000.

Os cinco dias atingiram o teto. A frequência está censurada em toda a
amostra. O ensaio registra custo e estabilidade desse caso. Medir a
frequência em rotinas da vila e mudanças em projetos exige outros
cenários.

## Reabertura e reprodução

O relógio foi reaberto em JSON e emparelhado com o corpo e as emoções do
mesmo corte. Comparamos os hashes canônicos do trio em 28.807, 29.250,
72.000, 115.200, 172.800, 259.200, 345.600 e 431.999 segundos. O segundo
corte preservou 37 segundos já usados do primeiro minuto. Nenhum dos
oito cortes divergiu. O teste com pressão também preservou o estado
após um dia inteiro e após duas meias jornadas com corte adicional.

| Instante | Avanço direto | Com retomadas |
| --- | --- | --- |
| 28.800 | `3b8aad7f914c7536` | Mesma abertura |
| 431.999 | `ea5387104788ff96` | `ea5387104788ff96` |

## Testes e custo

A primeira execução falhou nos três arquivos pela ausência dos módulos
e das operações na API. Com o formato de abertura e o avanço simples
do corpo, 11 dos 22 testes falharam. A implementação do agendamento
levou os 22 ao verde.

Dois controles posteriores reproduziram uma contagem atribuída à
correção recebida no meio da reflexão e a aceitação de um minuto
adulterado, mesmo com o hash recalculado. A versão do início do minuto
e a conferência da agenda e dos sorteios corrigiram ambos. Outro teste
reproduziu a reinserção de um impulso já atendido ao reler a mesma
fonte no segundo 29.243. O novo controle compara o resultado completo
com a execução sem a releitura.

Rode na raiz do projeto com as dependências instaladas.

```bash
npx vitest run --project engine --project scripts src/village/reflections.test.ts packages/engine/src/index.test.ts scripts/eval/village-reflections.test.ts src/village/claims.test.ts src/village/emotions.test.ts src/village/needs.test.ts scripts/eval/village-claims.test.ts scripts/eval/village-emotions.test.ts scripts/eval/village-needs.test.ts --maxWorkers=1
node scripts/eval/village-reflections.ts
```

No Mac mini, os nove arquivos focados passaram com 89 testes em um
processo por vez. O pico registrado para a suíte foi de 438 MiB. O
ensaio executável fez uma execução de referência e vinte repetições de
todo o roteiro. A média foi de 26,16 ms e o p95 de 35,84 ms por
repetição. O processo do ensaio teve pico de 188 MiB. O relógio externo
inclui a montagem e as comparações de todas as retomadas. Esses tempos
ficam fora dos hashes.

## Verificação de revisão após um minuto concluído

Na base de integração `2eece0f`, uma reabertura aceitou a lembrança
concluída por 0 com uma revisão na qual apenas 2 recebeu o relato.
O teste registrou uma falha entre 26. A verificação passou a consultar
a leitura de 0 no instante inicial de cada episódio concluído. A troca
indevida retornou `INVALID_REFLECTION` e a revisão compatível com uma
correção posterior preservou a reflexão. Os nove arquivos passaram com
90 testes, pico de 472 MiB e mínimo recuperável de 7.096 MiB no Mac mini.
A repetição dos oito cortes preservou o hash `ea5387104788ff96`.
As vinte repetições adicionais deram média de 29,49 ms e p95 de 40,28 ms,
com pico de 173 MiB e 6.858 MiB recuperáveis.

## Limites e reversão

O tempo da máquina depende de carga e ambiente. As repetições do mesmo
cenário medem estabilidade e custo de execução, sem estimar a frequência
de outros moradores. O registro privado não cria fala, nova entrega,
plano ou intervenção social. A retenção de todos os eventos exige
medição em horizontes mais longos. Diante de divergência, guardar
entradas, recibos e o primeiro corte divergente. Retomar o último estado
válido anterior à abertura e reverter a dupla de operações como previsto
no [ADR 0064](<../architecture/adr/0064-village-reflections.md>).
