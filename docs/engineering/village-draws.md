# Sorteios endereçados da vila

> **TEM-02 · 2026-12-19.** Extensão versionada do sorteador para a modalidade
> `vila`, com chave de campanha, endereços estáveis e recibos. A referência é o
> [contrato observável da vila](<../architecture/village.md>) §3.4 e §8, o
> [ADR 0035](<../architecture/adr/0035-village-addressed-draws.md>) e os
> [vetores de referência](<../../eval/village/draws/README.md>). O código está em
> `packages/engine/src/village/philox.ts` e `draws.ts`; o oráculo independente,
> em `scripts/eval/village-draws-oracle.ts`.

## 1. Escopo e autoridade

O sorteio endereçado decide **quais sorteios existem e como cada um é
reproduzido**, sem tocar no modo de conversa. Ele fixa a chave de campanha, o
endereço de cada ocasião, o gerador por contador, a rejeição sem viés, o recibo
e o registro canônico dos recibos. O sorteio não escolhe parâmetros culturais,
não agenda eventos (TEM-03), não decide regras econômicas nem persiste arquivos
(ARQ-02/ARQ-03). Nenhum observador, leitura, ramificação ou proposta descartada
consome sorteios. A independência estatística das chaves não é demonstrada só
por existirem; a comparação de custo e de vetores fica para a avaliação de cada
domínio.

**Sinal de bloqueio.** Colisão de endereços ou alteração de uma sequência
histórica já gravada. **Retomada.** Versionar o domínio novo, separar sua
inicialização e repetir o caso afetado com o menor endereço possível.

## 2. Chave, endereço e codificação

A **chave** `DrawKey` tem 64 bits em duas palavras u32 (`low`, `high`): é a chave
da campanha, ou uma chave experimental compartilhada por um par controlado. O
ramo identifica arquivo e cache; **não entra na chave**. Para comparar duas
execuções irmãs, as ocasiões comprovadamente correspondentes usam a mesma chave
e o mesmo endereço; um filho ou contrato exclusivo de um lado recebe causa e
entidade próprias. Não se força a mesma escolha quando o suporte mudou.

O **endereço** `DrawAddress` tem os campos abaixo. O campo `cause` é a
ocorrência semântica da entidade naquele segundo, derivada de uma causa estável
(por exemplo, um contrato de trabalho), com unicidade conferida por quem cria a
ocasião; nunca é o número de inserções numa fila ou o cursor de um heap.

| Campo | Bits | Regra |
| --- | ---: | --- |
| `version` | 2 | Versão do perfil; a atual é `1`. Versão desconhecida é recusada. |
| `domain` | 8 | Domínio estável: `SHARED_SHOCK`, `DIRECT_CHOICE`, `CONDITIONED_CHOICE`, `PRIVATE_SEARCH`, `TIE_BREAK` ou `ENCOUNTER`. |
| `purpose` | 8 | Código estável do propósito, atribuído pelo catálogo da regra que sorteia. |
| `entity` | 32 | Identidade estável da entidade. É o id direto; não se aplica hash de 32 bits a um identificador arbitrário. |
| `instant` | 32 | Segundo da campanha. Os 50 anos de 365 dias cabem em 1.576.800.000 s < 2³². |
| `cause` | 24 | Ocorrência semântica da entidade naquele segundo, da causa estável (0 a 2²⁴ − 1). |
| `position` | 16 | Posição local do sorteio naquela ocasião (0 a 65.535). |
| `attempt` | 6 | Tentativa de rejeição (0 a 63), calculada pelo sorteio; não faz parte do endereço público. |

As palavras do contador Philox estão em ordem fixa: palavra 0 = `version`,
`attempt`, `position`, `domain` (dos bits mais altos aos mais baixos);
palavra 1 = `cause`, `purpose`; palavra 2 = `entity`; palavra 3 = `instant`.
Valores fora da largura do campo são recusados com `ADDRESS_OVERFLOW` antes de
qualquer truncamento; domínio desconhecido ou campo não inteiro é
`INVALID_ADDRESS`; versão diferente da atual é `UNSUPPORTED_ADDRESS_VERSION`.
Se um domínio precisar de mais bits, cria-se uma versão nova do perfil, sem
remapear endereços já usados.

O **próximo endereço** de um sorteio é o mesmo endereço com `position + 1`. No
limite 65.535, `nextAddress` é `null` e a ocasião precisa de causa nova; o
sorteio no último endereço válido continua aceito.

## 3. Gerador e vetores de referência

O gerador é **Philox4x32-10** (Random123: contador de 128 bits, chave de 64
bits, dez rodadas). As multiplicações são decompostas em metades de 16 bits,
para que nenhum produto saia dos inteiros exatos do motor. A implementação está
em `philox.ts`; o modo de conversa continua com `sfc32` e os oito fluxos de
`simulation-model` §15.

Os vetores conhecidos foram conferidos contra `tests/kat_vectors` de
[DEShawResearch/random123](https://github.com/DEShawResearch/random123): com
contador e chave nulos, a saída começa em `6627e8d5`; com todas as palavras
`ffffffff`, em `408f276d`; com os dígitos de pi, em `d16cfe09`. Os vetores
completos e os recibos de sorteio estão em
[eval/village/draws/reference.json](<../../eval/village/draws/reference.json>).
Um oráculo independente com `BigInt` confere o gerador, a codificação do
endereço e o sorteio completo; o teste offline compara 4.096 palavras Philox,
2.048 endereços e 1.024 sorteios com o motor.

## 4. Sorteio sem viés, suporte e massa

Para um limite `bound` inteiro em `1..2³¹`, o teto é
`2³² − (2³² mod bound)`. O sorteio formula uma palavra de 32 bits por
tentativa, começando em `attempt = 0`; rejeita palavras `≥` o teto e aceita a
primeira abaixo dele. A rejeição só altera os seis bits de `attempt` do
contador local: os outros endereços não mudam. O limite de rejeição é 64; se
nenhuma palavra for aceita, o resultado é `REJECTION_LIMIT_EXCEEDED`, sem laço
sem fim e sem truncar a palavra.

O `DrawSpec` tem duas formas: `UNIFORM { bound }` escolhe um inteiro em
`[0, bound)`; `WEIGHTED { weights }` tem pesos inteiros ≥ 0 com total em
`1..2³¹`, sorteia o índice com probabilidade proporcional ao peso, nunca escolhe
peso zero e devolve `outcome` dentro do suporte. `support` registra o intervalo
uniforme ou os índices de peso positivo; `mass` é o `bound` ou o total dos
pesos. Um `bound` inválido é `INVALID_BOUND`; pesos inválidos são
`INVALID_WEIGHTS`.

O **recibo** (`DrawReceipt`) guarda a chave, o endereço, a especificação, o
limite de rejeição, a tentativa aceita, o teto, a palavra aceita, o resultado,
o suporte, a massa e o próximo endereço. `drawVillage` é uma função pura: ler ou
pré-visualizar um endereço não consome nada. `claimDraw` acrescenta o recibo a
um livro (`DrawLedger`): o mesmo endereço com o mesmo pedido devolve o mesmo
recibo com `first: false`; outro pedido no mesmo endereço é `DRAW_CONFLICT`. Os
recibos ficam ordenados por um critério fixo (instante, entidade, causa,
posição, domínio, propósito, versão), de modo que a ordem das chamadas não muda
o livro.

## 5. Domínios e isolação

| Domínio | Uso | Isolação |
| --- | --- | --- |
| `SHARED_SHOCK` | Choque externo compartilhado, como a chuva de uma bacia num dia. | A mesma chave e o mesmo endereço dão a mesma chuva nos dois lados de um par. |
| `DIRECT_CHOICE` | Decisão individual direta. | Muda só o resultado daquele endereço. |
| `CONDITIONED_CHOICE` | Escolha condicionada, com suporte e massa registrados. | O resultado fica no suporte; outro suporte não herda o mesmo sorteio. |
| `PRIVATE_SEARCH` | Tentativa privada de busca. | Endereços próprios; descartar ou repetir não altera o mundo. |
| `TIE_BREAK` | Desempate por permutação uniforme. | A ocasião tem entidade e causa próprias. |
| `ENCOUNTER` | Ocasião local de um encontro. | Não usa o sorteio do relógio da vila nem o do modo de conversa. |

Nenhuma função observacional sorteia. Inserir uma leitura, abrir um inspetor,
ramificar ou rejeitar uma proposta de retorno deixa iguais os endereços e os
resultados das ocasiões comuns; a busca privada vive no domínio
`PRIVATE_SEARCH`. Repetir uma tentativa descartada devolve o mesmo recibo (ou o
mesmo conflito) e não avança nenhum outro endereço. O registro de recibos é do
motor; a gravação durável de campanhas pertence ao servidor e às tarefas de
arquivo.

## 6. Limites, testes e reversão

**Coberto pelos testes enxutos.** Inversão da ordem de cadastro ou de
iteração; leitura passiva e tentativa privada sem alterar a chuva; só uma
decisão alterada mantendo o choque comum; endereços de fronteira e recusa de
estouro; tentativa rejeitada e limite de rejeição; suporte e massa da escolha
ponderada; repetição idempotente e conflito no livro; vetores publicados e
oráculo independente. Os cenários menores estão na seção TEM-02 do
[backlog](<test-backlog.md>).

**Fora do escopo.** O benchmark de custo por milhão de chamadas, a prova de
independência estatística, a persistência dos recibos e a integração com a
agenda (TEM-03) ou com a economia. O perfil de endereços cobre 50 anos de
segundos da campanha; outro horizonte exige versão nova. A mudança de regra que
altere um vetor de referência exige versão nova do gerador e atualização deste
documento e do ADR. A reversão é retirar os módulos novos (o modo de conversa e
os formatos antigos ficam intactos) e preservar os vetores e os recibos já
gravados.

## 7. Referências

- [Contrato observável da vila](<../architecture/village.md>), §3.4, §7.1 e §8.
- [Pesquisa incorporada](<../planning/research-findings.md>), R04 e R14, e
  [estudo](<../studies/AI-Fantasy-Pesquisa.md>), R04 «Endereço do sorteio e
  campanha pareada».
- [ADR 0035](<../architecture/adr/0035-village-addressed-draws.md>).
- [Vetores de referência e reprodução](<../../eval/village/draws/README.md>).
