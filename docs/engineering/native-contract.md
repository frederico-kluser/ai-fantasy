# Contrato de execução e vetores de transição

[Ficha RIG-01](<../planning/prompts/RIG-01.md>) · [Matriz de origem](<../planning/native-matrix.md>) · [Vetores v1](<../planning/native-vectors.json>) · [ADR 0090](<../architecture/adr/0090-native-gpu-engine.md>)

## Plano de conferência anterior à coleta

1. **T1.** Comparar a matriz com o [arquivo de b5b06fd](<../planning/archive/ROADMAP-legacy.md#dag>) na ordem da fotografia. Exigir os 125 IDs, 60 PRs distintos já integrados, 65 sem integração e um destino válido ou uma retirada motivada por ID. Recontar por decisão e por destino. Substituir um ID por outro já registrado, remover uma linha e apontar para um destino inexistente em cópias separadas. As três cópias devem falhar. Conferir os cinco vetores por cálculo direto das saídas.
2. **T2.** Fixar os fatos da [regressão do inventor](<../planning/archive/ROADMAP-legacy.md#regressão-do-inventor>). Repetir cada situação com e sem grupo. Esperar execução por experiência, espera por indecisão ou gesto indisponível. Uma testemunha só vê a execução. O inventor não acrescenta prestígio a si mesmo. Tornar positiva a influência em uma cópia com grupo e exigir recusa.
3. **T3.** Oferecer a prova de crédito do PR histórico 155 como resultado de GPU. A triagem deve rejeitar a origem mesmo com saldo correto e rótulo de execução nativa. Repetir trocando apenas a linguagem alegada e inserindo uma dependência de cliente. Nenhuma prova antiga habilita um despacho. Um controle positivo deve permitir a leitura como referência documental.

Os cinco vetores v1 fixam entradas e saídas esperadas para futuras fichas. A conferência aqui é documental. Atestar transformação exige depois uma execução física sob o [protocolo de qualificação](<gpu-qualification.md>). O resultado de cada caso precisa vir de uma revisão identificável do dispositivo.

## Limites do produto

O contrato v1 liga uma receita versionada a uma revisão imutável de mundo. A biblioteca nativa Rust aceita dados locais. Um consumidor pode sair logo após salvar e outro processo pode abrir a mesma raiz. Repetir uma operação com a mesma chave e o mesmo conteúdo recupera o recibo. Reutilizar a chave com conteúdo diferente ou escrever contra revisão vencida falha antes da publicação.

| Responsável | Entrada e trabalho autorizado | Saída e condição de recusa |
| --- | --- | --- |
| Aplicação externa | Escolhe receita, semente, pedidos, perspectiva e apresentação. | Recebe dados públicos do contrato. Não edita as páginas nem escolhe a consequência de uma ação. |
| Biblioteca Rust no host | Confere formato, versão, limites e tamanho, coordena o driver, transfere bytes e grava o diário. | Só anuncia um corte validado. Falha de capacidade, dispositivo ou I/O conserva a última raiz durável e identifica o motivo. |
| Kernels escritos em Rust | Geram território, população e passado. Resolvem relógio, eventos, conflitos, sorteios, semântica, redução de escala, reconstrução e filtragem de consultas. | Uma candidata inteira com fatos, efeitos, causas e futuro validado ou uma recusa sem publicação parcial. |

O [contrato público](<../../ROADMAP.md#contrato-público-proposto>) não importa cliente, servidor, IA, runtime TypeScript ou código da matriz histórica. O host pode ler metadados exportados. Sem GPU qualificada não pode gerar, avançar, reconstruir ou produzir uma projeção nova. Uma página de observação deve identificar data, revisão, perspectiva, unidades e lacunas. Ler não consome um sorteio nem modifica a agenda. O primeiro alvo é Linux x86-64 e RTX 4070 Laptop, com a reserva e o recuo do [orçamento](<gpu-qualification.md#orçamento-verificável>).

## Procedência da fotografia

A revisão `ed973011228be4d0a157d87340458869fff6070e` registrou a conferência original de RIG-01. Naquela revisão, a fotografia do protótipo diferia do objeto Git `d466c94c65e7244473a30887efda4a61e291fe67` apenas pelo cabeçalho. Com os dois índices em `docs/planning/archive/`, a conferência a seguir restaura em memória o cabeçalho e os caminhos originais dos links antes de calcular o mesmo hash. A coluna de integração da matriz usa exclusivamente as linhas da fotografia que começam a evidência por ✅. O [arquivo](<../planning/archive/ROADMAP-legacy.md#trabalho-salvo>) e o [patch](<../planning/retomada-2026-12-22-inventor.patch>) acompanham um clone do projeto. As pontas locais são referências de procedência, dispensáveis para ler ou conferir os vetores abaixo.

| Objeto na pausa de 22/12/2026 | Revisão Git | Conteúdo que delimita o caso |
| --- | --- | --- |
| Base antiga | `e7da73db89f29bda4a2f2d47ac83893852c75b7d` | Último crédito integrado no [PR 155](https://github.com/frederico-kluser/ai-fantasy/pull/155). |
| Inventário | `b5b06fd8e20009fb8187f92bfcc1cddea706dd22` | Documento arquivado e regressão, sem avanço de produto. |
| CUL-01 | `a5f63228bef24f093612abbcb5164af0cb85d4ab` | [PR 158](https://github.com/frederico-kluser/ai-fantasy/pull/158) aberto na pausa. Pressão de grupo e exemplos pessoais. |
| TEC-01 | `30bd331fa31d3c317e4c6fbe307a64f20970abb0` | Técnica 20, experiência 12, prática 13 e encontro 54. O patch registra a correção combinada com CUL-01. |
| DIL-03 | `e4ab18cc6d648b713fe993e3117161d7cf2c755b` | Comparar decisões após mudar a história mantendo o controle cego. |
| ECO-07 | `01a3fc96ef7aadd95c074a68ff2d4f463f4b159a` | Requisito de transferência com vínculo preservado, ainda sem execução. |
| OBSERV-03 | `a939150ac6fbd42fd89d234ca311fc405c44253c` | Indicadores públicos e lacunas, sem transportar o painel. |
| RET-00 | `9bd7702d298051a55be2bc249719b937dd74c1db` | Correção de junção posterior ao PR 95. O ID continua contando uma vez. |

## Leitura dos vetores v1

No [arquivo de casos](<../planning/native-vectors.json>), cada domínio declara origem, ficha de destino, entrada reduzida e saída. O esquema é de comparação. Não assume que a interface binária futura terá esses campos. A ordem de cada lista é significativa. Todos os números são inteiros. Os casos não dependem de semente ou campanha particular.

### Tempo

[Calendário de TEM-01](<../../packages/engine/src/village/calendar.test.ts>). Repetir os doze meses sem ano bissexto. O instante zero abre o dia 1 do mês 1 do ano 1. Para cada segundo consultar ano, mês, dia e segundo dentro do dia. O ano tem 31.536.000 segundos. O instante anterior à virada ainda é 31 de dezembro. Cinquenta anos fecham em 1.576.800.000 segundos, o início do ano 51.

### Família

[Eventos de VID-04](<../../packages/engine/src/village/family.test.ts>). Cada evento contém ID, segundo, tipo, origem e destino. `END` aponta apenas para o ID encerrado. Cada consulta escolhe último evento incluído e segundo da leitura. Aplicar apenas vínculos iniciados e ainda vigentes naquele segundo. A coabitação é simétrica. A primeira consulta considera somente a adoção. Entre os segundos 9 e 10 o cuidador muda de 5 para 4 e a coabitação de 4 para 2. Pais 2 e 3, adoção por 4 e autoridade legal sobre 0 conservam as respectivas origens.

### Crédito

[Protocolo de ECO-06](<village-credit.md>) e [livro sintético](<../../eval/village/economy/credit.md>). A ordem da saída após cada ação é caixa do credor, caixa do devedor, direito, dívida e os dois patrimônios líquidos. O contrato tem mandatos válidos e os dois aceites. A assinatura sozinha não emite dinheiro. Desembolsar e cobrar uma vez dá um nominal de 33. Pagar 13 antes do dia 6 deixa 20. A estimativa de recuperação após o vencimento é privada. O perdão bilateral de 5 reduz o nominal para 15 em ambas as contas. A soma dos caixas e a soma dos patrimônios ficam em 120 em todos os cortes.

### Autoria

A [falha original](<../planning/archive/ROADMAP-legacy.md#regressão-do-inventor>) era `INVALID_EVIDENCE` quando o grupo induzia a busca de uma relação do ator consigo mesmo. O morador 0 já domina a técnica 10, tem material e tempo para o experimento 12 e tenta os passos indicados. A prática 13 só ocorre na primeira linha. O gesto é o primeiro passo, com índice começando em 1. Cruzar cada linha com os dois regimes do campo `groups`. No segundo regime, o ator e a testemunha 1 pertencem ao mesmo grupo desde o instante zero.

| Passos e prática | Sem grupo | Mesmo grupo | Exemplo pessoal e projeção |
| --- | --- | --- | --- |
| 4, 7 com prática | DO por EXPERIENCE | DO por EXPERIENCE | Autor 0, fonte 12, uma ação visível. |
| 4, 7 sem prática | WAIT por UNDECIDED | WAIT por UNDECIDED | Autor 0, fonte 12, nenhuma ação visível. |
| 1, 2 sem prática | WAIT por UNAVAILABLE | WAIT por UNAVAILABLE | Nenhum exemplo, nenhuma ação visível. |

A influência vale zero nos seis casos. Quando existe exemplo, a origem é `INVENTED`, sem prestígio ou grupos atribuídos ao exemplo. O evento de invenção e o encontro são distintos. A testemunha pode ver o gesto executado no encontro, sem receber o motivo privado.

### Retorno

[Década de Vale e Porto](<reconstruction-oracle.md#3-década-em-vale-e-porto>). Enumerar BC, BD, CC, CD, DC e DD nessa ordem. A letra esquerda é o par de A e a direita identifica quem morre. Multiplicar os pesos de união e morte. B está ausente na separação do ano 5. BC e BD são excluídos. Os pesos restantes somam 16 e a probabilidade de CD é 9/16. Com os dois fatos de CD documentados, a massa condicional é 9/9. Fixar a união com B esgota seis alternativas sem solução. Interromper após duas exige resultado inconclusivo. O saldo do Vale é `4 + 1 − 1 + 1 − 1 = 4` e o bem F7 continua com B.

Para a junção independente de três janelas de F7, cada extremidade escolhe um dos quatro titulares. As duas junções internas exigem igualdade. Há `4⁶ = 4.096` triplas e `4⁴ = 256` cadeias válidas. As duas ordens de parentização conservam os titulares externos ou recusam a cadeia inteira, sem publicar prefixo.

## Conferência reproduzível

Executar os blocos na mesma sessão Bash a partir da raiz do repositório atual, com Git, GNU awk, sha256sum, sed e jq. Eles usam apenas documentos e dados pequenos. Conferir as saídas com os cálculos anteriores. A soma por destino permite identificar uma linha transferida para a ficha errada.

### T1 · Origem, cobertura e contagem

```bash
set -euo pipefail
legacy=docs/planning/archive/ROADMAP-legacy.md
native=docs/planning/archive/ROADMAP-native.md
matrix=docs/planning/native-matrix.md
vectors=docs/planning/native-vectors.json
scratch=$(mktemp -d)
trap 'rm -f "$scratch/duplicate" "$scratch/missing" "$scratch/target" "$scratch/social" "$scratch/client" && rmdir "$scratch"' EXIT
legacy_snapshot() {
  printf '# ROADMAP — AI Fantasy · Hermeneutic Core\n'
  sed -e '1,3d' \
      -e 's@](<\.\./\.\./\.\./@](<@g' \
      -e 's@](<\.\./\.\./@](<docs/@g' \
      -e 's@](<\.\./@](<docs/planning/@g' "$legacy"
}
test "$(legacy_snapshot | git hash-object --stdin)" = d466c94c65e7244473a30887efda4a61e291fe67

count_origins() {
  awk -F ' [|] ' '
    function key(cell, a) { split(cell,a,/\[|\]/); return a[2] }
    function stop(why) { print "Recusa", why, FNR > "/dev/stderr"; bad=1; exit 1 }
    /^\| \[[A-Z]+-[0-9][0-9]\]/ {
      if (FILENAME!=ARGV[3] && !index($1,"(<../prompts/")) next
      id=key($1)
      if (FILENAME==ARGV[1]) {
        order[++n]=id
        pr[id]="—"
        if ($4 ~ /^✅/) {
          if (!match($4,/#[0-9]+/)) stop("PR")
          pr[id]=substr($4,RSTART,RLENGTH)
        }
      } else if (FILENAME==ARGV[2]) {
        known[id]=1
      } else {
        if ($1!="| [" id "](<archive/ROADMAP-legacy.md#" tolower(id) ">)") stop("âncora")
        if (seen[id]++ || order[++m]!=id || pr[id]!=$2) stop("origem")
        if ($2!="—" && (prs[$2]++ || $6 !~ /^`[0-9a-f]{40}` [|]$/)) stop("PR ou revisão")
        if ($2=="—" && $6!="— |") stop("crédito indevido")
        if ($3 !~ /^(Reaproveitar|Refazer|Retirar)$/ || length($5)<15) stop("decisão")
        dest=$4=="Fora" ? $4 : key($4)
        if ((dest=="Fora")!=($3=="Retirar")) stop("retirada")
        if (dest!="Fora" && (!(dest in known) || $4!="[" dest "](<prompts/" dest ".md>)")) stop("destino")
        counted[$3]++
        totals[dest]++
      }
    }
    END {
      if (bad || n!=125 || m!=125 || length(prs)!=60 || length(totals)!=84) exit 1
      if (counted["Reaproveitar"]!=34 || counted["Refazer"]!=81 || counted["Retirar"]!=10) exit 1
      for (d in totals) print d, totals[d]
    }
  ' "$legacy" "$native" "$1"
}
count_origins "$matrix" | LC_ALL=C sort
test "$(count_origins "$matrix" | LC_ALL=C sort | sha256sum)" = "4a55d2e43882926022226ecee45c2fa9c302b395f6aec4985d01bdb7e5019150  -"
sed 's/BASE-02/BASE-01/g; s/#base-02/#base-01/g' "$matrix" > "$scratch/duplicate"
sed '/^| \[BASE-01\]/d' "$matrix" > "$scratch/missing"
sed 's/\[RIG-01\](<prompts\/RIG-01.md>)/[RIG-99](<prompts\/RIG-99.md>)/' "$matrix" > "$scratch/target"
for defect in duplicate missing target; do
  if count_origins "$scratch/$defect"; then exit 1; fi
done
jq -e '
  .version == 1 and .nativeImplementations == 0 and
  ([.time,.family,.credit,.authorship,.return] | all(.input != null and .expected != null)) and
  .time.input.seconds == [0,31535999,31536000,1576799999,1576800000] and
  .time.expected == [[1,1,1,0],[1,12,31,86399],[2,1,1,0],[50,12,31,86399],[51,1,1,0]] and
  .family.input.queries == [[10,0],[17,9],[17,10]] and
  [.family.expected[] | [.parents,.adopters,.legalParents,.caregivers,.housemates]] ==
    [[[2,3],[4],[],[],[]],[[2,3],[4],[4],[5],[4]],[[2,3],[4],[4],[4],[2]]] and
  (.credit.expected | length == 6 and all(.[0]+.[1]==120 and .[2]==.[3] and
    .[0]+.[2]==.[4] and .[1]-.[3]==.[5]) and .[3]==.[4] and
    .[3]==[83,37,20,20,103,17] and .[5]==[83,37,15,15,98,22]) and
  .return.expected.queries[0].weights == {"CC":3,"CD":9,"DC":1,"DD":3} and
  [.return.expected.queries[] | [.result,.total]] ==
    [["valid-candidate",16],["valid-candidate",9],["proved-impossible",0],["inconclusive",null]] and
  .return.expected.windows == {"triples":4096,"accepted":256,"refused":3840,"parenthesizations":2}
' "$vectors"
```

### T2 · Controle de autoria

Expandir as três saídas esperadas nos dois regimes de grupo. A alteração negativa incide apenas na cópia com grupo da primeira linha. As [seis observações históricas](<../planning/native-authorship.json>) vêm do ensaio combinado de CUL-01 e TEC-01 com o patch, em pares sem e com grupo. O campo `observer` conta ações públicas e `digest` só compara decisões do protótipo dentro de cada par. O controle do patch confirma que a comparação do autor com o morador está preservada.

```bash
test "$(git hash-object docs/planning/retomada-2026-12-22-inventor.patch)" = 18f0341a9b874708de92b9201a55689bd0873d3a
jq -e '
  .authorship as $a |
  $a.input.groups == [[],[{"id":1,"members":[0,1],"from":0,"until":null}]] and
  $a.input.cases == [{"steps":[4,7],"practiced":true},{"steps":[4,7],"practiced":false},
                    {"steps":[1,2],"practiced":false}] and
  [$a.expected[] | [.action,.cause,.by,.source,.via,.prestige,.groups,.influence,.visible]] ==
    [["DO","EXPERIENCE",0,12,"INVENTED",0,[],0,1],
     ["WAIT","UNDECIDED",0,12,"INVENTED",0,[],0,0],
     ["WAIT","UNAVAILABLE",null,null,null,null,[],0,0]]
' "$vectors"
social=docs/planning/native-authorship.json
test "$(git hash-object "$social")" = 2d4ac0147946f4dfab17f49e69e9b657b119a481
check_authorship() {
  jq -e --slurpfile v "$vectors" '
    length==6 and all(.error==null) and
    ([range(0;3) as $i |
      .[2*$i] as $a | .[2*$i+1] as $b | $v[0].authorship.expected[$i] as $expected |
      $a.group==false and $b.group==true and ($a|del(.group))==($b|del(.group)) and
      [$a.action,$a.cause,$a.by,$a.influence,$a.observer] ==
      [$expected.action,$expected.cause,$expected.by,$expected.influence,$expected.visible]
    ] | all)
  ' "$1"
}
check_authorship "$social"
jq '.[1].influence=1' "$social" > "$scratch/social"
if check_authorship "$scratch/social"; then exit 1; fi
```

### T3 · Separação de evidências

A lista de origens históricas é fechada. Uma evidência só entra neste catálogo para a finalidade `reference`. O solicitante não pode reclassificar um artefato alterando a linguagem alegada. Esta triagem documental não concede aceite de GPU a nenhum artefato. A conferência dos recibos nativos cabe à [RIG-03](<../planning/prompts/RIG-03.md>).

```bash
credit_blob=$(git hash-object eval/village/economy/credit.json)
test "$credit_blob" = 46d6816cf38928a1fae3b3f28333833896431868
admit_reference() {
  jq -e --arg purpose "$1" --arg language "$2" --arg blob "$credit_blob" '
    $purpose == "reference" and $language == "TypeScript" and
    $blob == "46d6816cf38928a1fae3b3f28333833896431868" and
    .source == "e7da73db89f29bda4a2f2d47ac83893852c75b7d" and
    .kind == "historical-reference" and .credit.origin == "ECO-06" and
    .publicContract == {"product":"rust-library","target":"sm_89",
      "domainExecutor":"gpu","cpuFallback":false,"clientDependencies":[],
      "serviceDependencies":[],"legacyDependencies":[]}
  ' "$3"
}
admit_reference reference TypeScript "$vectors"
if admit_reference native TypeScript "$vectors"; then exit 1; fi
if admit_reference native Rust "$vectors"; then exit 1; fi
if admit_reference reference Rust "$vectors"; then exit 1; fi
for dep in clientDependencies serviceDependencies legacyDependencies; do
  jq --arg dep "$dep" '.publicContract[$dep]=["foreign"]' "$vectors" > "$scratch/client"
  if admit_reference reference TypeScript "$scratch/client"; then exit 1; fi
done
```
