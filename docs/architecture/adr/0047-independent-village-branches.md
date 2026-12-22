# ADR 0047 — Bifurcar uma campanha em revisões confirmadas

- **Estado** Proposto
- **Data** 2026-12-22
- **Escopo** ARQ-04 e R05
- **Relacionados** [ADR 0041](<0041-village-checkpoints.md>), [ADR 0045](<0045-village-chunked-storage.md>) e [ramos da vila](<../../engineering/village-branches.md>)

## Contexto

Uma intervenção pode começar antes de um vencimento e mudar apenas uma
das trajetórias. Sobrescrever o instantâneo do ancestral invalida a
comparação. Usar o ID de um ramo como semente também dificulta comparar
duas respostas ao mesmo choque.

## Decisão

O motor deriva um índice privado de um prefixo confirmado. O manifesto
versão 1 registra campanha, ancestral, ramo, revisão de corte, raiz,
confirmação do manifesto de armazenamento e duas escolhas de chave. A
chave de choque é opcional. A comparação usa o encadeamento confirmado
e informa a primeira revisão divergente.

O servidor monta uma pasta privada com cópias dos blocos e manifestos
verificados até o corte. Confere de novo a cópia e publica por renomeação
no mesmo volume. Uma otimização de cópia na escrita é permitida pelo
sistema de arquivos. O prefixo não recebe escritas pela API de ramos.
Cada sufixo tem sua própria fila e seus próprios recibos de publicação.
Projeções, caches e blocos sem confirmação ficam fora do prefixo.

## Alternativas e consequências

Uma referência viva ao diretório do ancestral economizaria cópias, mas
tornaria a leitura dos filhos dependente da integridade posterior do
ancestral. Links físicos permitiriam que uma escrita direta no arquivo
atingisse ambos os lados. A estratégia escolhida suporta restauração em
qualquer ordem e custa uma cópia do prefixo em volumes sem clonagem.
A verificação integral em cada operação prioriza correção no ensaio
pequeno. O custo de uma vila de 50 anos continua sem medição.

## Verificação e reversão

Bifurcar antes do pagamento, publicar só no segundo ramo, reabrir em ordens
opostas, comparar o primeiro com a origem e testar corrupção, concorrência
e falha de publicação. Preservar diretórios e leitor em caso de reversão.
A campanha original permanece legível por ARQ-03.
