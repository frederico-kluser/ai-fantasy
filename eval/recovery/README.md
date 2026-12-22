# Exemplos locais de recuperação

Na raiz do projeto, com Node 24 e as dependências locais instaladas, execute
o [ensaio de ENT-01](<../../scripts/eval/campaign-recovery.ts>).

```bash
node scripts/eval/campaign-recovery.ts
```

Cada execução gera uma pasta temporária exclusiva, instala as cópias em
destinos novos e remove a própria pasta ao terminar. Os comandos de inspeção,
cópia, restauração e migração rodam em processos locais novos, em sequência.
Uma execução bem-sucedida imprime um JSON com `observed` e `signature`. A
assinatura é o SHA-256 da forma canônica de `observed`, sem tempos, nomes de
arquivo locais ou capacidade do disco. Confira os valores no
[relatório](<../../docs/evaluation/2026-12-22-ent-01-campaign-recovery.md>).
Os hashes das fontes variam se a revisão do projeto mudar.

## O que é legado

- A gravação de [promise](<../legacy/fixtures/promise.session.jsonl>) é a
  conversa v1 com motor 0.12.0. O controle usa o
  [recibo congelado](<../legacy/receipts/promise.json>) para os hashes da cena
  original e do ramo que para no primeiro passo.
- A gravação de [três personagens](<../legacy/fixtures/engine-0.2.0/three-characters.session.jsonl>)
  pertence ao motor 0.2.0. A cópia preparada com essa gravação no lugar da
  conversa atual deve ser recusada por exigir o leitor ausente.
- A mídia de referência v1 é uma amostra sintética construída pelo
  [gerador de exemplos](<../../scripts/eval/campaign-recovery-example.ts>)
  sem chamar o escritor v2. Nunca foi distribuída em versão do produto.
  Contém `history/` e `manifest.json`. A confirmação do manifesto cobre os
  campos `formatVersion`, `engine`, `presets` e `files` em formato canônico.
  Cada linha de `files` declara `path`, `bytes` e `digest`.

## O que se confere

A conversa e a vila usam o mesmo ID 78 em espaços de nomes separados.
A vila inclui um ramo próprio a partir da revisão 1. O leitor reabre os dois
ramos na revisão 2. O [procedimento](<../../docs/engineering/campaign-recovery.md>)
fixa as sementes, os dois destinos de avanço e os controles de sorteio.

O ensaio prepara uma mídia v2 direta, interrompe a migração da mídia v1,
restaura essa mídia, repete a migração e restaura as duas cópias v2.
Cada restauração compara o inventário da origem com o do novo destino,
refaz a prova de histórico e reabre a pasta pelos repositórios locais do
servidor. As falhas são induzidas apenas no espaço de teste, sem desligar a
máquina ou encher o disco.
