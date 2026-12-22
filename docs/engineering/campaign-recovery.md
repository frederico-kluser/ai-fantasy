# ENT-01 — Cópia e recuperação local de campanhas

O procedimento opera com o servidor parado, em diretórios locais sob o controle
do operador. Uma pasta de dados pode conter a [conversa v1](<legacy-reference.md>)
e a [vila v1](<village-observatory.md>) com seus [ramos](<village-branches.md>).
Cada modalidade conserva o leitor e as regras de sua própria história.
O [ADR 0078](<../architecture/adr/0078-local-campaign-recovery.md>) define a mídia.

## Plano anterior à coleta

Base `911754128abc817466c090727c407e5c4c385861`. O [ensaio](<../../scripts/eval/campaign-recovery.ts>)
usa dados sintéticos em pastas distintas do volume de testes, sem chave, rede,
servidor HTTP ou modelo. A unidade é uma pasta de dados completa. Repetir com as
mesmas entradas e comparar todos os compromissos e os bytes dos arquivos de campanha.
Os tempos da fila medem a execução técnica e não constituem orçamento de desempenho.

- Conversa `78`, gravação [promise](<../../eval/legacy/fixtures/promise.session.jsonl>)
  com sementes 11 e 23, regras 0.12.0, presets 0.1.0 e formato 1. Incluir uma
  segunda fatia bifurcada. O controle de dependência é a gravação de
  [0.2.0](<../../eval/legacy/fixtures/engine-0.2.0/three-characters.session.jsonl>).
- Vila `78` com 100 fundadores, semente 7801, palavra alta 70, dois pais e seis
  vagas por lar. Usar o calendário `FOUNDING_LIFE` v1 e publicar os dias 0 e 90.
  Bifurcar a revisão 1 em um ramo de ID 7, com chave 7802/70, e avançá-lo até o dia 10.
  O mesmo ID de campanha nos dois modos testa a separação de espaços de nomes.
- Mídia 1 de referência gerada para o ensaio, com inventário de bytes. A mídia
  2 inclui provas de replay, perfis, versões, hashes e vínculos de origem. O pedido
  de migração conserva os IDs e os arquivos originais em cópia independente.
  A versão da mídia é separada da versão dos formatos de conversa e vila.

## Lista anterior aos testes

1. Inspecionar uma pasta mista sem escrita, produzir cópia, restaurar em destino
   novo e conferir inventário, histórias, versões, estado, revisão, corte e sorteios.
   Reabrir a mídia 1 e migrá-la para 2 conservando ambas legíveis.
2. Retirar um bloco e truncar uma fatia em cópias distintas. Recusar cada mídia
   antes de instalar um destino parcial. Recusar alteração da confirmação.
3. Simular espaço insuficiente antes de gravar. Interromper a migração antes da
   troca de manifesto. Reabrir a origem e ler sua última revisão após a interrupção.
4. Recusar a campanha antiga cuja versão do motor não está disponível, um perfil
   desconhecido, um destino ocupado ou dentro da origem e um caminho por link.
5. Comparar os controles de sorteio, as assinaturas dos arquivos e as revisões
   novamente após os casos adversos. Uma divergência impede aceitar a recuperação.
6. Fixar a confirmação fora da mídia. Recusar outra confirmação no comando de
   restauração e não copiar blocos pendentes, dados de ambiente ou caches.
   Uma divergência em uma linha de sorteio, mesmo com o estado final intacto,
   deve bloquear uma nova cópia.

## Controle independente de reabertura

Após a primeira coleta e antes de repetir a prova, acrescentar a leitura da
pasta restaurada pelos três repositórios do servidor. Conferir as fatias e
a próxima transição com o replay comum, os hashes de
[promise](<../../eval/legacy/receipts/promise.json>) e o relógio de cada
revisão pelo leitor do calendário.

## Procedimento do operador

Use o Node 24 do projeto e uma instalação local verificada. Pare os processos
que possam escrever na pasta de dados. Escolha uma pasta de origem e um diretório
pai já existente em volume local. O destino de cada escrita precisa ser inédito.
Use um volume com suporte a `fsync` de arquivos e diretórios e a renomeação
atômica entre pastas irmãs. Reserve ao operador o acesso de escrita às duas
pastas durante todo o procedimento.
A ferramenta não cria uma conta, não abre uma porta nem usa uma chave de inferência.

Na raiz do projeto, supondo que `../copias` e `../ensaios` já existam, confira
primeiro a origem e o espaço previsto para o novo destino. Substitua os nomes
pelos diretórios locais desejados. As operações de leitura dispensam destino.

```bash
node scripts/recovery.ts inspect ./data ../copias/vila-01
node scripts/recovery.ts backup ./data ../copias/vila-01
node scripts/recovery.ts inspect ../copias/vila-01
node scripts/recovery.ts restore ../copias/vila-01 ../ensaios/vila-01
node scripts/recovery.ts inspect ../ensaios/vila-01
```

Guarde a confirmação de mídia retornada pelo segundo comando em local independente
e compare-a com a da inspeção. Para exigir a correspondência no próprio comando,
passe o valor de `confirmation` como último argumento de `restore` ou `migrate`.
Quando a confirmação já está guardada na variável local `CONFIRMACAO`, a forma
é `node scripts/recovery.ts restore ../copias/vila-01 ../ensaios/nova "$CONFIRMACAO"`.
Se a confirmação não for passada, a verificação se limita à coerência interna
dos arquivos e do manifesto. Compare a assinatura de história e a do inventário
entre a origem e a última leitura. Abra a pasta restaurada como `DATA_DIR` em uma
instância local separada, confira as sessões e reabra o código da vila. O atalho
do navegador pode se referir a uma campanha de outra pasta. Se houver divergência,
pare a instância de ensaio e volte ao `DATA_DIR` anterior. Nenhum comando exige apagar
o original, substituir uma pasta existente ou reaproveitar a única cópia disponível.

Para atualizar uma mídia de referência 1, verifique-a e guarde o resultado antes
de criar a nova cópia. Preserve a antiga com seu leitor.

```bash
node scripts/recovery.ts inspect ../copias/legada
node scripts/recovery.ts migrate ../copias/legada ../copias/atual
node scripts/recovery.ts inspect ../copias/atual
node scripts/recovery.ts restore ../copias/atual ../ensaios/atual
```

A inspeção com destino estima a alocação de cada arquivo e diretório em blocos
do volume. Ela usa a mesma estimativa da operação de cópia ou migração. Para
restaurar, inclui ainda a reserva conservadora de espaço para o manifesto. O
servidor e outros escritores devem continuar parados até o fim da verificação.
Mesmo depois de um cálculo favorável, uma quota pode impedir a gravação.

A restauração requer uma mídia com manifesto íntegro. A migração aceita somente
a mídia 1. Para uma pasta de dados nativa, inclusive gravações antigas ainda
legíveis, use `backup`. Um erro encerra o comando com diagnóstico e código de
saída não zero. Os comandos bem-sucedidos devolvem contagens, versões e assinaturas
em JSON, sem imprimir o conteúdo das sessões, os nomes do elenco ou caminhos.

## Fronteira de cada leitor

| Leitor | Dados verificados | Limite |
| --- | --- | --- |
| Conversa | Documento da campanha e todas as fatias JSONL reconhecidas, incluindo ramificações | Sessão 1, motor 0.12.0 e presets 0.1.0. Sem carregar outro motor ou baixar pesos. |
| Vila | Índice, recibos, manifestos e blocos confirmados do ramo original e seus descendentes | Histórico 1 de ARQ-03, ramos 1 de ARQ-04 e perfil de calendário `FOUNDING_LIFE` 1 de OBSERV-01. |
| Mídia 1 | Inventário de nomes, tamanhos e SHA-256 de cada arquivo com dependências declaradas | Exemplo de referência criado para esta tarefa. A versão 1 da mídia nunca foi um lançamento histórico. |
| Mídia 2 | Inventário, dependências, prova lógica por campanha e origem da migração | O leitor local confere a prova novamente. Uma versão futura exige outro leitor. |

A cópia contém somente as campanhas reconhecidas. Configurações, `.env`, credenciais,
modelos, caches, arquivos de trabalho, blocos preparados e manifestos ainda ausentes
do índice ficam fora da cópia. A primeira gravação sem fatia ou a vila sem primeira
revisão não formam uma história recuperável. Um arquivo não pode exceder o limite
de 32 MiB. A descompressão de cada bloco tem o mesmo limite de saída. A verificação
lê um arquivo por vez e percorre as revisões confirmadas em ordem.

As sessões podem conter texto pessoal e informações privadas do elenco. Mantenha o
destino sob o mesmo controle de acesso da origem. SHA-256 detecta diferenças de bytes
em relação à referência. A verificação local pressupõe uma confirmação confiável
guardada fora da mídia. Não autentica terceiros nem cifra as campanhas. Veja a
[política de segurança](<../../SECURITY.md>) e as
[licenças do projeto](<../architecture/adr/0019-licenses-in-the-typescript-project.md>).

## Garantias da cópia e limites de recuperação

O utilitário monta a lista de arquivos a partir dos leitores locais. O inventário
usa caminhos relativos em ordem de unidades UTF-16, tamanho e SHA-256 dos bytes.
O campo `inventory` resume a lista. O campo `history` resume versões, estados,
revisões e os controles de sorteio. A confirmação cobre o documento canônico
sem seu próprio campo `confirmation`. O formato atual registra em `parent` a
confirmação da mídia de referência que originou a migração. Na cópia direta esse
campo vale `null`. Uma pasta nativa é indicada pela versão 0 no relatório da
ferramenta, sem envelope externo.

A gravação prepara uma pasta privada `.ent-01-*` no pai do destino, confere
os arquivos e o histórico a partir dela, depois relê a origem. Para a mídia,
grava e verifica `manifest.next`, sincroniza o arquivo e renomeia-o para
`manifest.json`. A pasta inteira passa a ter o nome de destino em uma única
renomeação. Cada gravação de arquivo e diretório é sincronizada. Uma falha
tratada antes da instalação descarta apenas a pasta criada nessa operação.
Uma queda física de energia pode deixar uma pasta de preparo. Ignore-a, confira
as mídias anteriores e tente de novo em outro destino. Se a sincronização do
diretório pai falhar depois da renomeação, confira o novo destino por `inspect`
antes de qualquer uso e preserve a origem.

O leitor da conversa refaz a abertura e cada ato a partir das entradas
simbólicas. Ele confronta as linhas de passo, sorteio e evento e preserva os
bytes de apresentação e das chamadas de IA. Para cada fatia, testa uma cópia dos
oito fluxos com limite 10.000 e propósito `RECOVERY_CONTROL`. Registra também o
hash da próxima transição sem entrada com seu primeiro sorteio, quando possível.
O leitor de vila exige um bloco por revisão do calendário. Ele refaz a fundação e
cada avanço, confere o prefixo de cada ramo e o último ponteiro confirmado.
O calendário atual só avança as idades. O controle usa o próximo segundo em
`DIRECT_CHOICE` e `SHARED_SHOCK`, com propósito 78, entidade, causa e posição
zero e distribuição uniforme de limite 10.000. Nenhuma prova avança a origem.

A versão 2 exige os mesmos arquivos de regras do motor, catálogos e perfil do
calendário, inclusive suas quebras de linha. Guarde separadamente a revisão do
projeto e o arquivo de dependências travadas usados na coleta. A ferramenta
recusa diferenças mesmo que o número da versão continue igual. Na versão 1,
apenas os números de versão estavam disponíveis, e o replay local é obrigatório.
Um arquivo desaparecido antes da primeira cópia pode ser indetectável se a
pasta nativa não possuir uma referência a ele. Compare sempre a primeira
inspeção com o histórico esperado pelo operador.

Os [exemplos](<../../eval/recovery/README.md>) e a
[evidência de recuperação](<../evaluation/2026-12-22-ent-01-campaign-recovery.md>)
permitem repetir o ensaio sem uma campanha pessoal.
