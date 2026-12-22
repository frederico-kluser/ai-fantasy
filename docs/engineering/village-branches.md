# Ramos e cortes da vila

ARQ-04 parte do [armazenamento em blocos](<village-storage.md>). O ramo 0
é a história original da campanha. Um novo identificador positivo seleciona
um diretório exclusivo dentro da campanha. Uma bifurcação parte de uma
revisão fechada identificada por número, raiz e confirmação do manifesto.
O identificador de campanha continua o mesmo em todos os blocos.

Somente o prefixo até o corte acompanha o novo ramo. O servidor valida todos
os blocos e copia só o histórico confirmado para uma pasta de preparação no
mesmo volume. A cópia usa clonagem de arquivo quando disponível. As páginas
compartilhadas pelo sistema de arquivos se separam na primeira escrita.
Em volumes sem essa operação o custo inclui a cópia integral do prefixo.
Não há links físicos. Um rename publica a pasta inteira. A primeira revisão
privada é a imediatamente posterior ao corte e o índice começa sem recibos
de escrita. Leituras, cache e novas publicações usam a identidade do ramo.

## Lista prévia de testes

- Bifurcar antes do vencimento, mesmo com revisões posteriores no ancestral.
- Avançar só o segundo ramo, abrir ambos em ordens opostas e comparar o prefixo.
- Compartilhar um choque de TEM-02 sem reutilizar o cache nem a chave de escolhas privadas.
- Recusar corte divergente, outra campanha, origem adulterada, versão desconhecida e id já ocupado.
- Repetir a mesma criação sem substituir o sufixo. Criar um descendente do segundo ramo.
- Recusar escrita no prefixo, isolar recibos, blocos preparados e chaves de publicação.
- Interromper a gravação e deixar o último estado íntegro recuperável.
- Publicar por dois caminhos equivalentes da mesma pasta e conservar só uma revisão concorrente.

## Comando e leitura

`createVillageBranchStore(dataDir, options)` recebe o mesmo limite de bloco e
a mesma opção de escrita atômica do servidor de ARQ-03. É uma API local do
servidor. O comando não abre uma rota HTTP nem requer o navegador.

| Operação | Entrada | Efeito ou valor |
| --- | --- | --- |
| `fork` | Campanha, ancestral, ramo, corte e chaves | Confere a cadeia e devolve origem e índice. Repetir o mesmo comando recupera também o sufixo atual. |
| `open` | Campanha e ramo | Confere a origem e todos os blocos confirmados antes de devolver o estado do arquivo. |
| `append` | Campanha, ramo, chave de publicação e blocos selados | Publica uma revisão do sufixo. O número da primeira peça menos um é a revisão esperada. |
| `read` | Campanha, ramo e digest | Lê apenas um bloco mencionado por uma revisão confirmada daquele ramo. |
| `compareVillageBranches` | Dois índices da mesma campanha | Informa a última revisão comum e a primeira diferença. O valor nulo indica igualdade de todo o histórico confirmado. |

Exemplo de comando com corte já confirmado no ancestral. Os dois digests são
ilustrativos e devem vir do ponteiro da revisão, sem recálculo pelo navegador.

```json
{
  "campaign": 7,
  "ancestor": 0,
  "branch": 2,
  "cut": {
    "revision": 1,
    "root": "aaaaaaaaaaaaaaaa",
    "manifest": "bbbbbbbbbbbbbbbb"
  },
  "choices": { "low": 1, "high": 2 },
  "sharedShock": { "low": 11, "high": 2 }
}
```

O manifesto versão 1 acrescenta `formatVersion` e `confirmation` ao comando.
A confirmação usa a representação canônica dos campos, com o domínio
`village-branch`. Ela detecta divergências acidentais. O arquivo é local e
pressupõe um diretório controlado por um servidor. Os números de identidade,
de revisão e as palavras de 32 bits das chaves passam pelo esquema estrito.
O ancestral 0 representa a campanha e os demais ancestrais precisam existir.
Um descendente parte do corte de seu pai ou de uma revisão posterior.

## Isolamento e sementes

O caminho é `village/campaigns/<campanha>/branches/<ramo>/`. Cada diretório
contém `origin.json`, `index.json`, `blocks/` e `revisions/`. O índice é o
único ponto de publicação do sufixo. O servidor serializa as escritas pelo
caminho absoluto normalizado do índice. Uma leitura concorrente vê uma
revisão fechada. O ramo original conserva os caminhos de ARQ-03.

`branchCacheScope` inclui campanha, ramo e confirmação. O consumidor também
inclui revisão, observador, consulta e versões das regras. O escopo sozinho
não identifica uma resposta. `branchDrawKey` escolhe a chave compartilhada
apenas no domínio `SHARED_SHOCK` e quando o comando a declara. Para um choque
pareado, endereço, especificação e chave comum devem coincidir. As demais
ocasiões usam `choices`. É possível conservar a chave original nos dois
ramos em um replay controlado. A bifurcação não sorteia nem altera o estado
do instante de corte.

## Custo, limites e reversão

O servidor revalida a cadeia a cada abertura, leitura e publicação. O custo
cresce com os bytes confirmados. A instalação usa cópia sequencial e guarda
em memória os resumos e manifestos. A descompressão de cada bloco segue o
limite do repositório. Medir o custo de histórias longas cabe a VIL-03.
A coordenação de vários processos, links simbólicos e volumes de rede fica
fora do modelo de um servidor local. O servidor só recebe IDs validados.

Falha antes da publicação deixa a revisão anterior utilizável. Uma pasta
temporária de criação nunca recebe um ID de ramo. Para reverter, preserve o
diretório de dados, o leitor v1 e a última revisão íntegra. Reabra uma cópia
do ancestral com ARQ-03. A reversão não mistura os sufixos nem apaga ramos.

Consulte o [ADR 0047](<../architecture/adr/0047-independent-village-branches.md>)
e a [verificação](<../evaluation/2026-12-22-arq-04-village-branches.md>).
