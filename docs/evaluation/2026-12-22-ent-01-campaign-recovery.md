# ENT-01 — Recuperação de campanhas em mídia local

## Resultado

A conversa e a vila de ID 78 reabriram juntas nos três destinos independentes.
Cada destino continha os mesmos **14 arquivos de campanha, 61.128 bytes**,
as duas fatias da conversa e os dois ramos da vila. A restauração da mídia 1
ocorreu imediatamente após a migração interrompida. As duas outras usaram a
mídia 2 migrada e a cópia direta. Os arquivos e diretórios da origem e da
mídia anterior mantiveram os mesmos nomes e bytes.

O [plano prévio](<../engineering/campaign-recovery.md>) fixa os casos e as
sementes. Depois das primeiras duas execuções, o ensaio passou a conferir cada
destino também pelos três repositórios do servidor. O replay comum refez cada
fatia, conferiu os estados com os [recibos históricos](<../../eval/legacy/receipts/promise.json>)
e reproduziu a próxima transição. O leitor do calendário reabriu a última
revisão de cada ramo, com o mesmo relógio e a mesma fundação.

## Histórico e próximos sorteios

O mundo da conversa tinha hash `c07d3a0a51869034`. As sementes de elenco e
cena foram 11 e 23. O controle dos fluxos é o hash do resultado de um sorteio
de cada fluxo em uma cópia. A próxima transição inclui o hash de estado do passo
e seu primeiro sorteio, quando presente.

| Fatia | Passos | Estado | Controle dos oito fluxos | Próxima transição |
| --- | --- | --- | --- | --- |
| 1 | 5 | `92982eeedcda7a40` | `f51ab0a4ce357f9d` | `2a325c0b5264c512` |
| 1-b | 1 | `a070151f7d5c8d2c` | `1bfb1036bee7a805` | `a321c803b2021863` |

Na vila de 100 pessoas, a fundação foi `5344aefa4b8bbbb1` e o calendário,
`5547daca50a52d62`. O ramo 7 partiu da revisão 1 do original e manteve a
confirmação de origem `f8450009c63ae691`. A chave de escolha do ramo foi
7802/70, a do choque comum 7801/70. Os recibos a seguir usam o segundo posterior
ao corte de cada ramo. Os instantes são diferentes.

| Ramo | Revisão | Segundo | Estado | Escolha direta | Choque compartilhado |
| --- | --- | --- | --- | --- | --- |
| 0 | 2 | 7.776.000 | `6be37d3f7b6260e4` | `89eb85e50722c32f` | `1bd11540346a16f6` |
| 7 | 2 | 864.000 | `5f10a074bee95e78` | `aa39a6ce6eee2734` | `4951ebdeb99e1518` |

O par raiz e manifesto da revisão final foi `438f9c32fe7d8226` e
`2da8e8a7e5c85957` na vila original, `b96dddbc218a584c` e `266f7be3a4392dcb`
no ramo 7. O perfil de idades não sorteia ações no futuro. Os dois controles
de próxima escolha exercitam os endereços de sorteio das chaves preservadas.

## Conferência adicional com o navegador e dois volumes

Os dois controles a seguir foram executados na revisão `73d36f3`. A abertura
pela interface usou o servidor local, Chromium 161.0.8219.4 e a IA falsa.
Os diretórios de dados eram temporários e independentes.

1. Criar 300 fundadores com semente 30412. Em duas abas, abrir a revisão 1.
   Pausar o painel da primeira, avançar até 01/01/0051 e atualizar a leitura.
   Confirmar a recusa da escrita com a revisão antiga na segunda aba. Reabrir,
   fechar o servidor, inspecionar a origem, copiar e restaurar com confirmação.
   Em outro navegador sem atalhos locais, usar **Abrir por código**. A revisão
   204 manteve os grupos de idade 0, 0, 60 e 240, o bloco `5209be6db685337a` e
   o estado `20a6aff7f624dd3e`. As quatro provas, histórias e inventários
   coincidiram nos 409 arquivos. O ensaio exercita o envelhecimento da coorte
   fixa. A validação de nascimentos, mortes e mobilidade cabe a VIL-05.
2. Com a pasta mista de 14 arquivos de ENT-01, copiar de um volume APFS para
   uma imagem APFS separada de 96 MiB no disco externo e repetir no sentido
   inverso. Conferir que os identificadores de dispositivo são diferentes.
   Restaurar em pasta nova no outro volume e inspecionar com os dois leitores
   nativos. As duas fatias e os ramos 0 e 7 reabriram nas duas direções.
   Origem e mídia conservaram seus bytes. Na cópia e na restauração, as
   permissões foram `0700` nas pastas e `0600` nos arquivos. Os volumes
   compartilham o disco físico, portanto a falha desse disco continua fora
   do controle.

O primeiro controle levou 43,1 s, com pico de 1.628 MiB e 5.942 MiB recuperáveis
no ponto de menor folga. O segundo levou 15,5 s, com pico de 289 MiB e
mínimo de 6.013 MiB. Os tempos incluem a preparação do ambiente temporário.

## Recusas

Cada controle deixou o destino ausente e os bytes de sua própria origem
inalterados. A interrupção ocorreu com a nova mídia preparada e
`manifest.next` sincronizado, antes da renomeação. O ensaio limitou a zero o
espaço disponível para o cálculo, sem ocupar o disco.

| Controle | Diagnóstico |
| --- | --- |
| Interrupção da migração 1 → 2 | `INTERRUPTED` |
| Bloco confirmado removido do ramo 7 | `INCOMPLETE` |
| Fatia truncada em 128 bytes | `HISTORY` |
| Manifesto truncado em 40 bytes | `MANIFEST` |
| Perfil desconhecido no manifesto de mídia | `MANIFEST` |
| Confirmação externa trocada | `CONFIRMATION` |
| Sessão do motor 0.2.0 sem leitor | `READER_REQUIRED` |
| Espaço disponível simulado em zero | `NO_SPACE` |

## Versões e reprodução

Use os [exemplos sintéticos](<../../eval/recovery/README.md>) e as fontes do
ensaio sobre a revisão `911754128abc817466c090727c407e5c4c385861`. O motor
foi 0.12.0, os presets 0.1.0 e as versões da sessão, do armazenamento, dos
endereços de sorteio e do perfil `FOUNDING_LIFE` foram 1.

| Referência | SHA-256 |
| --- | --- |
| História lógica | `62932e32c7542c426b99554d4375a4d414538ed54ff618627f2c4b8389932e07` |
| Inventário | `839d7b4f4b7e8cc2cdd40465897a6eda94768c3220ec89a58902b37144ba8639` |
| Mídia 1 | `38d3a72b2b0ed154c7bb0fa1a1a58ecc97256f6838942af7b2594c5626db2d74` |
| Mídia 2 migrada | `c6ba58e4fe3e070624829c5e95f053e49734106d1ad3545033bc9df24476f327` |
| Mídia 2 direta | `98afd66d8d31e3870b1140444df078e788bf656a09a47c987f4b67172e76a602` |
| Resultado canônico | `a83391549ca9756a812c98d814544bfef601f2aac2620eb99453bd531c2ea18a` |
| Regras | `78affdc17bf2c7b33cc545a83c0a5c2e98235bb98f25e2837d17da6b4258b8f1` |
| Catálogos | `b76bb43b6bae53fc2eb2342e6e1797414e411541b24e134612119af021312a59` |
| Perfil de calendário | `8b1a1f014caaea2c180ba61de618c5351f08e37af2b15dfe175a17e3784c57a4` |
| [Ensaio](<../../scripts/eval/campaign-recovery.ts>) | `8c53c08dc9f7e3ef7c5a28e2a8494a68ce25011675e838b48611c5dd783c4068` |
| [Gerador e leitores independentes](<../../scripts/eval/campaign-recovery-example.ts>) | `68ef13e1beb693609b40acf8706d7270de06864d544de0ed79bea25688215811` |
| Fila local do Mac mini | `33edcd1f5800b4eaf518db70aa2c1306ef2532debb2c0e0cfe137d6ab87fd7d0` |
| Monitor da fila | `a88207a8c9092df244553c09e0f4dda921c3b259e1f050aa224b6a0125355f60` |

As confirmações 2 diferem porque a migração inclui a confirmação da mídia
anterior. Uma mudança nas fontes de regras, no perfil ou nos bytes de compressão
pode mudar os hashes em outra revisão. O controle de recuperação de cada rodada
exige igualdade entre a referência local e cada pasta restaurada.

```bash
npx vitest run --project scripts scripts/recovery.test.ts --maxWorkers=1
node scripts/eval/campaign-recovery.ts
node scripts/eval/campaign-recovery.ts
```

O teste inicial falhou com a ausência de `recovery.ts`. A conferência adicional
falhou antes da inclusão de `checkNativeReaders`. Os 14 casos passaram após a implementação,
inclusive o de adulteração de um sorteio, caminhos por link, destino existente
e exclusão de arquivos ainda sem confirmação.

## Ambiente e limites

Mac mini ARM64, Darwin 27.2.0, Node 24.22.3 e zlib
`1.3.2.1-motley-285e94b`. O trabalho usou uma fila com um processo de teste
por vez e diretórios temporários em volume externo. Cada comando do ensaio
rodou em um processo Node novo, em sequência. As quatro saídas JSON foram
idênticas. As duas últimas incluíram a leitura independente pelos repositórios
do servidor.

| Execução | Parede observada pela fila | Pico de RSS do grupo | Mínimo recuperável no Mac |
| --- | --- | --- | --- |
| Testes das duas modalidades | 8,2 s | 592 MiB | 6.395 MiB |
| Recuperação com conferência independente 1 | 11,8 s | 369 MiB | 6.252 MiB |
| Recuperação com conferência independente 2 | 7,4 s | 378 MiB | 6.208 MiB |

O monitor da fila interrompe trabalhos abaixo de 3.584 MiB recuperáveis ou
ao exceder 2.600 MiB de RSS do grupo. Os valores são amostras do monitor
externo e incluem preparação e verificações. A ferramenta funciona sem esse
monitor e não precisa de credenciais nem de serviços de IA.

A mídia 1 é uma referência sintética. A sessão histórica de motor 0.2.0
continuou recusada. Nenhuma regra foi convertida para tentar executá-la.
O ensaio avalia uma interrupção controlada antes da troca de manifesto,
com o operador como único escritor. Perda de energia, escrita concorrente,
outros sistemas de arquivos e perfis de campanha mais longos precisam de
controles próprios. Para voltar, use a pasta original ou a mídia anterior
conforme o [procedimento](<../engineering/campaign-recovery.md>).
