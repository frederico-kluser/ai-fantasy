# Filiação e família de criação na vila

A VID-04 separa a ascendência de cada morador dos vínculos que se formam na
vida cotidiana. O registro usa os identificadores de [TEM-01](<village-time.md>),
as datas de [VID-01](<village-life-stages.md>) e os sorteios de
[TEM-02](<village-draws.md>). O perfil 1 é um cenário fictício.

## Lista de testes

- Uma adoção sem ascendência comum preserva os genitores conhecidos. A adoção,
  o vínculo legal, a convivência e o cuidado podem envolver pessoas diferentes.
- Uma mudança de casa e de responsável encerra só os vínculos indicados.
  Consultar antes e no instante da mudança distingue os dois períodos.
- Irmãos com o mesmo par de genitores, em casas diferentes, têm a mesma
  contribuição de origem e sorteios próprios. Trocar a casa mantém os sorteios.
- Inverter a ordem dos vínculos de abertura conserva o documento canônico.
  A geração também funciona quando o id do descendente é menor que o do genitor.
- Recusar um ciclo indireto e um ciclo que atravessa a adoção. Indicar a
  relação causadora e conservar a última revisão válida.
- Recusar idade incompatível, pessoa ausente, vínculo duplicado e data
  desconhecida quando ela for necessária para conferir a filiação.
- Recusar fatos retroativos, encerramento repetido, perfis adulterados, versões
  desconhecidas e campos de crença ou de competência vindos do arquivo.
- Reabrir a família e repetir a sequência com os mesmos recibos e hash.

## Hipóteses do perfil 1

O cenário aceita até dois genitores declarados por pessoa. Ele adota o início
da etapa adulta de VID-01 para verificar a idade do genitor no nascimento e
a idade do responsável legal ou adotivo ao iniciar o vínculo. A referência
é a data exata ou a imputação já registrada. Ausência de data mantém a
filiação em aberto se a idade for necessária. Esses limites servem ao ensaio
da vila, sem pretensão de validade clínica, jurídica ou histórica.

Os dois eixos sintéticos são sensibilidade a novidades (`novelty`) e a um
ritmo regular (`rhythm`). O modelo usa a média inteira dos dois valores de
origem, com 5000 bp para cada genitor desconhecido. Combina essa base e um
sorteio uniforme de 0 a 10000 por média inteira. Os pesos iguais, o ponto
médio neutro e a uniformidade tornam a conta verificável. São hipóteses de
teste, sem estimativa de herdabilidade. O domínio é `DIRECT_CHOICE` de
TEM-02, com finalidades 40 e 41, entidade igual ao morador, instante igual
ao nascimento ou zero para fundadores anteriores à época ou sem data,
causa e posição zero. Cada par morador/eixo ocorre uma vez.

O escopo exclui atribuir crenças, competências, moralidade, ofício, sucesso,
renda, afeto ou comportamento pela origem. A formação de traços por vivências
cabe à [PSI-04](<../planning/prompts/PSI-04.md>). O motor de conversas
continua com os próprios traços e aptidões.

## Contrato de abertura e continuidade

A API pública de `@ai-fantasy/engine` recebe um `VillageLifeState` válido.
O chamador usa `parseVillageLifeState` para decodificar dados externos.
`createVillageFamily(life, { key, ancestry })` recebe os vínculos `PARENT`
de [LAR-01](<village-foundation.md>) que o cenário declara como ascendência.
A lista pode ser vazia. O motor confere os ids, as duplicatas, o limite de
dois genitores e os ciclos antes de calcular as idades. O par
`(parent, child)` ordena os vínculos. A idade mínima do perfil 1 é a
primeira etapa adulta, aos 18 anos civis completos. O cálculo usa o
aniversário observado de TEM-01.

A ordem de cálculo das sensibilidades segue os nascimentos e, em caso de
empate, os ids. Essa ordem garante que o valor de um genitor já esteja
disponível quando o motor calcular a base do filho. O vetor final segue a
ordem de id. A reprodução usa a mesma chave de campanha, com recibos
completos nas duas posições de cada morador. Dois sorteios independentes
podem coincidir em valor.

O documento tem `formatVersion` e `profile` iguais a 1. O campo `cohort` é o
hash canônico do calendário e da lista ordenada de ids e nascimentos.
Uma data imputada conserva o intervalo e a imputação de VID-01. Alterar
essa coorte requer uma nova abertura. O hash serve à comparação de replay.
Não autentica o autor da gravação nem distingue campanhas iguais.

## Fatos e inspeção

`recordFamilyEvents(life, family, events)` aceita um lote de fatos e avança
a revisão até `life.instant`. Um lote vazio só avança a observação. Cada
fato tem um id `fact` único no histórico e um instante `at`. A alocação
global do id cabe ao chamador de TEM-01. Um lote novo pode chegar fora de
ordem. O motor o ordena por instante e id do fato e recusa inserções
anteriores à última observação ou que reordenem o prefixo aceito. Um erro
recusa o lote inteiro.

| Fato | Origem e destino | Efeito consultável |
| --- | --- | --- |
| `ADOPTION` | Adotante e pessoa adotada | `adopters` e `adoptedChildren` |
| `LEGAL_PARENT` | Responsável legal e pessoa sob responsabilidade | `legalParents` e `legalChildren` |
| `CARE` | Cuidador e pessoa que recebe cuidado | `caregivers` e `dependents` |
| `COHABITATION` | Duas pessoas que vivem juntas | `housemates` nos dois sentidos |
| `END` | `link` aponta para o fato de abertura | Encerra só o papel indicado |

Os quatro primeiros fatos usam `source` e `target`. É permitido acumular
papéis diferentes. Um mesmo papel com os mesmos participantes só pode
reabrir depois de encerrado. O par de convivência é simétrico. Adoção e
filiação legal passam pela mesma verificação de ciclo da ascendência.
Encerrar esses papéis preserva o caminho parental histórico para a checagem
de ciclos. Cuidado recíproco é permitido. O fato de cuidado não mede tempo,
atendimento ou capacidade. A convivência declarada tampouco concede posse,
acesso ou um endereço de LAR-01.

`familyAt(family, resident, at)` devolve `null` para pessoa ausente ou
instante fora de `[since, instant]`. Os papéis valem desde a abertura até
o fim exclusivo. As listas de ids vêm em ordem crescente. A ascendência
aparece sempre em `parents` e `children`. A consulta serve ao motor e à
avaliação. Uma cópia para o NPC ou para a narração exige verificação de
perspectiva conforme [ARQ-01](<village-archive.md>).

## Validação, falhas e reversão

`parseVillageFamily(raw, life)` aplica o esquema estrito, valida a coorte,
refaz os sorteios e compara os valores e recibos. A ordem canônica do
arquivo deve estar preservada. O leitor reaplica os fatos na janela
registrada. `FAMILY_CYCLE`, `IMPOSSIBLE_AGE` e `UNVERIFIED_AGE` indicam o
vínculo ou o fato recusado. `VARIATION_MISMATCH` indica divergência em
relação aos valores calculados. A última revisão válida continua íntegra.

A abertura histórica preserva a coorte fixa. Em [VID-05](<village-births.md>)
a extensão `arrivals` lista os ingressos posteriores à abertura, com morador
e segundo derivados das datas de nascimento. A lista acompanha o novo hash
da coorte. Um vínculo anterior ao nascimento é recusado. Antes do ingresso,
a consulta da pessoa devolve `null` e a dos pais omite o novo filho. O
documento sem ingresso conserva a forma anterior. Para reverter esta etapa,
desative o consumidor do documento e volte à revisão anterior da biblioteca.
A fundação, o estado de vida e as sessões de conversa conservam seus
formatos. Guarde um documento v1 já emitido junto do estado de vida
correspondente para repetir o cenário.

Consulte o [ADR 0050](<../architecture/adr/0050-village-family.md>) e o
[caso de duas famílias](<../../eval/village/family/README.md>).
