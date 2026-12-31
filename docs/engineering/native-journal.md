# Diário do relógio de eventos

[LIN-01](<society-dag.md#lin-01>) · [Relógio](<native-timeline.md>) · [API Rust](<../../crates/engine/src/journal.rs>) · [Exemplo completo](<../../crates/engine/examples/check_journal.rs>)

Uma viagem pode estar em andamento no momento de salvar. O diário guarda o instante de partida, o prazo, os eventos futuros e os resultados já confirmados, inclusive disputas perdidas. A reabertura confere cada trecho na GPU antes de permitir a continuação.

## Plano de testes

1. Interromper uma viagem depois de uma disputa. Reabrir em outro processo e acrescentar um evento. Comparar decisões, sorteios, ações ativas e agenda com o avanço direto da GPU. Conferir os bytes do segundo corte entre execuções e larguras.
2. Alterar o próximo sorteio. Exigir recusa da soma inválida antes da submissão. Refazer a soma e exigir divergência na GPU. Tentar voltar no tempo e preservar o corte confirmado.
3. Interromper uma escrita após 17 bytes e disputar um nome já publicado. Verificar os bytes anteriores, a ausência de uma publicação parcial e a continuação a partir do nome confirmado.

## Salvar e continuar

O primeiro comando recebe os eventos de `Clock`. Os comandos seguintes informam o instante final inclusivo e apenas os eventos novos. A biblioteca inclui as pendências da última resposta. Cada agenda aceita até 16 eventos no total. O consumidor mantém IDs únicos na agenda e envia juntos os competidores antes de fechar o instante da disputa.

```rust
use hermeneutic_core::{LocalGpu, clock::Clock, journal::{Command, Journal, JournalError}};
use std::{fs::File, path::Path};

fn pausa(gpu: &LocalGpu, inicio: Clock, destino: &Path) -> Result<usize, JournalError> {
    let diario = Journal::start(gpu, inicio, 15, 64)?;
    diario.publish(destino)
}

fn continuar(gpu: &LocalGpu, origem: &Path, destino: &Path) -> Result<usize, JournalError> {
    let mut diario = Journal::reopen(gpu, File::open(origem)?, 64)?;
    diario.advance(gpu, Command { until: 22, events: vec![] }, 64)?;
    diario.publish(destino)
}
```

`records()` devolve os comandos e os cortes na ordem de confirmação. `latest()` expõe o corte atual com a agenda restante, os IDs ativos e a prévia do próximo bloco Philox. O cursor avança uma posição por decisão, inclusive na perda de uma disputa. As recusas do relógio deixam o diário intacto. A CPU administra arquivos, limites e submissões. Todas as decisões e os dois lados da comparação de trajetórias vêm da GPU.

## Publicação e recuperação

Cada comando confirmado aumenta `revision()` em um. A primeira revisão vale 1 dentro do diário. Para guardar uma versão use `publish` com um nome novo em diretório local de confiança. O [publicador Unix](<../../crates/engine/src/checkpoint.rs>) cria um arquivo privado no mesmo diretório, grava o diário completo, sincroniza o arquivo e cria um vínculo físico sem substituir outro nome. Depois remove o nome temporário e sincroniza o diretório. O retorno identifica a revisão persistida.

O consumidor guarda o último par de caminho e revisão confirmado até o sucesso de outra publicação. Em caso de erro, reabre o par anterior. Uma falha após criar o vínculo pode deixar um nome novo visível sem confirmação. Nunca escolher automaticamente o arquivo de nome mais recente. `save` apenas grava um fluxo e pode deixar um prefixo em caso de falha.

## Formato HCJ1

O [codificador](<../../crates/engine/src/journal/wire.rs>) grava inteiros sem sinal em ordem de bytes little-endian, sem alinhamento implícito. Contagens e comprimentos ocupam 32 bits. Cada evento ocupa 40 bytes na ordem de RIT-01.

| Parte | Conteúdo |
| --- | --- |
| Cabeçalho | Oito bytes `HCJ1LE\r\n`, instante inicial, semente e cursor de 64 bits, contagem de comandos |
| Comando | Segundo alvo de 64 bits, contagem e eventos novos em ordem de entrada |
| Corte | Comprimento em bytes, instante, semente e cursor, contagem e eventos pendentes, contagem e decisões, contagem e IDs ativos de 64 bits, quatro palavras de 32 bits do próximo sorteio |
| Decisão | Evento completo, concessão de um byte e sorteio de 32 bits |
| Fecho | FNV-1a de 64 bits sobre todos os bytes anteriores |

O arquivo admite de 1 a 256 comandos. Cada recibo ocupa de 52 a 820 bytes. O leitor limita a entrada a 377.900 bytes e sonda mais um byte para recusar excesso. Confere versão, soma, contagens, tamanhos e fim exato antes de enviar comandos. Cada recibo é uma referência para comparação integral com a resposta da GPU. Um arquivo com soma refeita e recibo divergente falha com `Mismatch`. A soma detecta danos de armazenamento. Ela não autentica o autor nem impede a troca por outro diário coerente. Usar armazenamento privado.

A abertura repete uma submissão por comando. Ao atingir o limite, o diário preserva a última revisão e recusa novas entradas com `Full`. HCJ1 cobre uma agenda de RIT-01. A retomada de cenas continua sujeita a [DT-05](<../planning/technical-debt.md>). Consulta por data e local, ramos da vila e respostas do jogo pertencem às fichas seguintes.

## Reprodução

No host, executar os testes de formato e publicação. Para o ensaio físico, preparar o [perfil M1](<native-metal.md#execução-local>) e reservar a GPU para uma carga supervisionada por vez.

```bash
cargo test --frozen -p hermeneutic-core --lib journal::tests
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_journal
target_dir="${CARGO_TARGET_DIR:-target}"
"$target_dir/release/examples/check_journal" "$target_dir/release/hc-guard"
```

O consumidor executa as larguras 64, 128 e 256 nessa ordem. Cada largura exige nove submissões de uma linha de `History`. O processo inicial confirma a pausa, testa a adulteração com soma refeita, tenta o retrocesso e continua. Outro processo reabre a pausa, continua, compara o avanço direto e reabre os dois comandos do arquivo final. O arquivo com soma inválida falha antes de qualquer envio.
