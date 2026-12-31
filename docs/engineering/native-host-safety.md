# Auditoria do host Metal na VRM-08

[Protocolo](<gpu-qualification.md#segurança-de-memória-em-execução>) · [Balanço no adaptador CUDA](<native-host-balance.md>) · [Ficha](<../planning/prompts/VRM-08.md>)

## Plano de testes

1. Medir blocos e bytes de Rust entre dois pontos de repouso, em todas as threads do processo. Recusar saldo de um bloco, alteração da quantidade mesmo com bytes iguais e divergência de bytes com contagens iguais. Reservar na thread principal e devolver em outra.
2. Medir descritores de arquivo e situação dos filhos no pai, com controles de descritor mantido e processo ainda não recolhido. Depois dos controles encerrar os recursos. Conferir a trava, os pares de comunicação, o término da thread de transporte e a saída observada de cada filho.
3. Conferir o conjunto de processos e os relatórios completos em 64, 128 e 256 threads. Separar o filho encerrado por sinal das sessões que devolveram um balanço interno. Recusar omissões, duplicações, recusas genéricas e sinais inesperados.
4. Durante um empréstimo de leitura válido de uma cópia de 16 bytes, compactar o mapa de intervalos da página e ocupar o espaço devolvido. Exigir que a leitura e a geração permaneçam íntegras e que a chave expirada falhe. Confrontar o recibo com a origem e repetir cancelamento e conclusão tardia.
5. Injetar uma falha assíncrona no adaptador após a confirmação física de um comando. Exigir que o resultado com erro impeça publicação, novos envios e reaproveitamento da sessão. Preservar a supervisão, descartar a cópia isolada e confirmar a retomada em outro processo.

## Escopo da medição

O [coletor](<../../kernels/metal/diagnostics/trace_host.py>) cria uma cópia temporária antes de compilar o executor. Preserva os kernels, a porta de admissão, o supervisor, o prazo e o verificador de conteúdo. A biblioteca de memória deve aparecer uma única vez no binário. Os contadores e o injetor existem apenas na cópia.

O [medidor](<../../kernels/metal/diagnostics/host_meter.rs>) conta reservas bem-sucedidas e devoluções do alocador Rust, inclusive as trocas de tamanho. O intervalo vai do início do processamento da linha de comando ao retorno de todas as suas operações. Antes do início, o processo inicializa os fluxos padrão, a thread atual, o relógio e a trava estática de admissão. No macOS a primeira aquisição dessa trava instala um mutex de 64 bytes que vive com o processo. A preparação exige uma trava ociosa e a solta imediatamente. Nenhum dispositivo é aberto nessa fase.

O supervisor deve conservar exatamente os descritores iniciais por número e tipo e terminar sem filhos. Um executor pode conservar esse mesmo conjunto ou abrir também o par de arquivos de cache do Metal. O medidor confere ambos os caminhos com F_GETPATH, exige os nomes `functions.data` e `functions.list` no mesmo subdiretório de `C/com.apple.metal` do usuário e registra apenas a quantidade. Recusa descritor extra, ausência de um dos arquivos, informação truncada ou diretório diferente. O cache pertence ao sistema. Esse contador cobre o heap Rust e a posse dos descritores da aplicação. Os objetos nativos entregues pelo driver têm [auditoria própria](<native-metal-balance.md>). O teste não mede reservas privadas internas do macOS.

## Matriz

- Repetir em 64, 128 e 256 threads as [fronteiras de HCVM](<native-hcvm-safety.md>) com e sem leitor. Verificar no [protocolo de sessão](<../../kernels/metal/diagnostics/host_sessions.py>) a ordem das autorizações, o gasto das cinco fases e o retorno à base. Para zero e excesso de uma linha, exigir a recusa específica e somente o balanço do pai.
- Para cada largura executar a sequência de publicação, recusas, retomada, filas e sorteios. Associar cada balanço interno à mensagem do respectivo trabalho. O supervisor recolhe também o processo congelado de cada largura, para o qual não há coleta interna após o sinal.
- Nas arenas e nas transferências, o [ensaio com leitor](<../../kernels/metal/diagnostics/host_compact.rs>) compacta o mapa de reservas por reaproveitamento de uma lacuna em duas partes. Confere endereço, bytes e geração do vizinho emprestado em uma cópia física já confirmada. Não desloca dados da página. Conferir separadamente as leituras antigas e a troca de raiz nos comandos de publicação.
- Em cópia isolada, converter em erro a observação de conclusão da última transferência depois que o dispositivo termina a cópia e antes que o slot fique visível. Exigir o fechamento do protocolo e a ausência de recibo do anel. Trata-se de injeção no adaptador, sem provocar falha no hardware. Executar a série íntegra em processos novos.

## Reprodução

Seguir o [ambiente Metal](<native-metal.md#execução-local>) com a GPU disponível e respeitar a pressão do sistema. Usar uma pasta nova. O teste do alocador global requer uma única thread de testes.

```bash
d=kernels/metal/diagnostics
out=$(mktemp -d)
rustc --edition=2024 -Dwarnings --test "$d/host_meter.rs" -o "$out/meter"
"$out/meter" --test-threads=1
python3 -B "$d/test_host_safety.py" -v
python3 -B "$d/host_sessions_test.py" -v
python3 -B "$d/trace_host.py" "$out/heap"
```
