# Verificação de nascimento, transferência e responsabilidade

> VID-05 · 2026-12-22 · [Contrato](<../engineering/village-births.md>) ·
> [ADR 0060](<../architecture/adr/0060-village-births.md>) ·
> [Entradas](<../../eval/village/births/README.md>)

## Protocolo e revisão

Árvore de VID-05 sobre `9c1f081`, incluindo a revisão da perda anterior
à abertura de um novo plano. Usamos Node 24 no Mac mini com um worker
por vez. A fundação, a vida, a família, a moradia, o perfil e o plano de
nascimento e a continuação compacta têm versão 1. A chave de sorteio tem
parte baixa 17 e parte alta 23. O tempo simulado vai de zero a 20.736.001
segundos. A causa de término foi o corte fixado após a perda do cuidador.

A lista precedeu a execução que acusou os módulos ausentes e quatro
operações públicas em falta. Com a abertura e a validação disponíveis,
13 dos 20 testes iniciais de VID-05 falharam. A primeira implementação
funcional passou nos 20 e na API. A revisão identificou dois riscos
adicionais na criação de um novo plano. Os testes reproduziram a aceitação
da chave antiga de um caso com outra data e a perda do histórico de óbitos
do plano anterior. O verificador de abertura passou a exigir fatos novos
para oportunidades e a conciliar as perdas já conhecidas.

## Controle dirigido

| Entrada | Esperado | Observado |
| --- | --- | --- |
| Duas casas e oito moradores. A pessoa 4 convida 0 para a casa 1 | O caso 20 acompanha a mudança no dia 120 | A primeira etapa no lar 0 indicou 40 minutos de apoio. Na segunda, o lar era 1 e a demanda 80. A mudança sem autorização foi recusada. |
| Nascimento no dia 240 | Uma nova identidade no domicílio de destino | Morador 8, ordinal 2 no lar 1 e posição `INFANT`. A consulta do segundo anterior omitiu essa pessoa. A ocupação começou no fato de criação. |
| Único responsável 1 perdido no segundo seguinte | Pendência de 80 minutos | O cuidador continuou na consulta histórica e deixou de aparecer na atual. O livro contou nove identidades históricas e um incremento. |
| Última vaga disputada por dois casos simultâneos | Duas identidades e uma ocupação nova | Os ordinais 2 e 3 permaneceram distintos. O segundo registro indicou `FULL`. A ordem inversa de entrada deu o mesmo estado. |
| Duas pessoas indicadas para cuidado, uma perdida no desfecho | Somente a disponível assume | A filiação declarou 0 e 1. O papel de cuidado ficou com 5. |
| Pessoa acompanhada perdida na metade do curso ou no instante do desfecho | Encerrar sem nascimento | A fase foi `INTERRUPTED` nas duas execuções. Permaneceram oito identidades. |
| Mudança após perda e retomada de checkpoint | Impedir novo ato do falecido | `INACTIVE_RESIDENT` na tentativa de mudança. Um novo plano com a perda consolidada classificou a oportunidade como `INELIGIBLE`. |

A abertura dirigida teve hash `637d6135b6ccaf47`. A comparação abaixo
usa o estado completo, incluindo os quatro livros, o plano e os recibos.

| Segundo | Nascimentos | Avanço direto desde a abertura | Restauração do corte |
| ---: | ---: | --- | --- |
| 10.368.000 | 0 | `5fd04b86d2ff5670` | `5fd04b86d2ff5670` |
| 20.735.999 | 0 | `aa0123d72ea13fc4` | `aa0123d72ea13fc4` |
| 20.736.000 | 1 | `136fe627ad3d7aba` | `136fe627ad3d7aba` |
| 20.736.001 | 1 | `10c3f56b3af0cd7b` | `10c3f56b3af0cd7b` |

A primeira divergência foi `null`. Repetir o fechamento no segundo
20.736.000 manteve a mesma identidade. O livro de óbitos de VID-06 e a
reconciliação de VID-07 são necessários para calcular a população viva.

## Controle espontâneo independente

Uma nova abertura apresentou quatro oportunidades elegíveis. Esperávamos
quatro recibos iniciais e um recibo de desfecho por caso iniciado.
Observamos quatro sorteios iniciais, um caso em curso e um sorteio de
desfecho. Ocorreu um nascimento e o hash final foi `34663a240a5b2186`.
Esses quatro exemplos foram usados apenas para conferir o protocolo.

## Custo, reprodução e reversão

No Mac mini passaram 151 testes em sete arquivos em 7,27 segundos com pico
residente de 431 MiB. Incluem 26 testes de VID-05, 31 de vida, 29 de família,
31 de moradia, 29 de saúde, três da API e dois dos controles. O ESLint dos
arquivos alterados e a verificação de tipos do motor também passaram.

Medimos 20 repetições do ensaio dirigido depois de uma observação inicial.
A média foi 39,61 ms e o p95 foi 50,69 ms, pelo posto 19. O processo do
ensaio atingiu pico residente de 169 MiB. A medição cobre os quatro cortes
e a reconstrução a partir da abertura. Não mede uma campanha de dez anos.

```bash
node scripts/eval/village-births.ts
npx vitest run --project engine --project scripts src/village/births.test.ts packages/engine/src/index.test.ts scripts/eval/village-births.test.ts src/village/family.test.ts src/village/housing.test.ts src/village/life.test.ts src/village/health.test.ts --maxWorkers=1
```

Se surgir divergência, vínculo impossível ou duplicação de criança, guardar
o plano e o primeiro corte afetado. Bloquear a consolidação e restaurar a
revisão anterior ao ingresso. A reversão conjunta das operações de vida,
família e moradia evita reler uma ocupação de nascimento com um leitor
anterior à transição `BIRTH`.
