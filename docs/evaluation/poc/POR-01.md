# POR-01

Perfil gpu

- T1 · O relógio produziu o mesmo vetor de 21.973 bytes no Apple M1 e na RTX 4070 Laptop. São 48 registros de RIT-01 e sete cortes por largura de execução, com 64, 128 e 256 threads. Conferimos ordem dos eventos, decisões, concessões, agenda, pausa, retomada, cursor e sorteios. O SHA-256 da saída é `e841491d15062c0173a2e4e4f7693486b4f6e8cc160f245a9de18c62ed410dbc`.
- T2 · Os dois perfis recusaram a plataforma incompatível, com código 1 e saída vazia. O perfil de referência da RTX é explícito. Os testes de modelo, arquitetura e placa integrada recusaram os dispositivos indevidos. Nenhuma simulação foi transferida para a CPU.
- T3 · Cada execução completa registrou 63 despachos do relógio e seis do contador. As quatro ferramentas do Compute Sanitizer acompanharam o processo filho na RTX. No M1 conferimos os modos comum, validação, balanço e margens. A supervisão permaneceu ativa nos dois perfis.

A prova cobre [os casos de relógio](<../../engineering/native-clock-profiles.md#plano>) da mesma revisão nas duas máquinas. A troca de salvamentos, a visita à vila e os moradores adicionais têm contratos próprios. Não há medição da capacidade máxima do motor.

## Mudança e identidade

A [primeira coleta](<POR-01-rtx.md>) registrou nove interrupções em CUDA, incluindo atrasos antes da autorização e um lançamento de 141.435 µs. Para um lote completo formado exclusivamente por `Timeline` e `Counter`, o cliente, o supervisor e o filho selecionam a [imagem clock](<../../../kernels/src/clock/mod.rs>). Ela usa as duas implementações Rust de `history` e a mesma entrada `hc_history_v1`. A GPU continua responsável pela validação das linhas, pelos sorteios e pelos efeitos. Lotes com outras regras conservam a imagem completa. O Metal usa suas bibliotecas próprias.

O PTX do relógio ocupa 94.942 bytes e tem SHA-256 `340681673e53d89d9dfb268acdd558387a4f61c1355522215ec52509d5ccaa63`. O PTX de `history` permanece com 1.023.109 bytes. Duas [construções isoladas](<../../engineering/native-module.md#receita>) reproduziram 51 módulos e 51 manifestos, byte por byte. Os 50 PTX anteriores permaneceram idênticos. O teste de seleção também cobre lotes mistos, carga incompleta e casos que devem continuar no módulo completo.

| Identificador | Valor |
| --- | --- |
| Base integrada | `097f71023f8c0561e03ea04cee769073e66e04af` |
| Revisão técnica | `0548e06b763a6556bfbaac02f3941172f66c6ded` |
| Árvore | `fe7e6ce88409e411e02b0fca5dc50e117e00a64b` |
| Linux | x86-64, RTX 4070 Laptop, capacidade 8.9, driver 610.57.04, Compute Sanitizer 2026.2.0.0 |
| macOS | Apple M1, macOS 27.2, Metal 32023.921 |
| Rust | 1.100.1 no host, nightly de 20/12/2026 para NVPTX |

## Tempos da RTX

O consumidor normal levou 43.714.713 µs nesta passagem e 117.215.604 µs na [passagem anterior](<POR-01-rtx.md>). As duas medições incluem o transporte e a preparação dos processos. A diferença observada não estabelece um ganho garantido. Para cada série, separamos o maior tempo desde o início do supervisor até o pedido, do pedido até a autorização e da autorização até a resposta. Esses máximos podem vir de chamadas diferentes. Só a última coluna é comparada com o limite de 100.000 µs por lançamento.

| Execução | Total em µs | Até o pedido em µs | Até autorizar em µs | Até responder em µs | Lançamento máximo em µs |
| --- | --- | --- | --- | --- | --- |
| Normal | 43.714.713 | 699.130 | 4.654 | 104.797 | 1.425 |
| racecheck | 142.253.921 | 1.114.407 | 13.261 | 211.570 | 21.328 |
| memcheck | 139.926.151 | 1.015.559 | 5.930 | 219.434 | 39.291 |
| synccheck | 143.320.982 | 1.091.337 | 6.319 | 199.140 | 7.267 |
| initcheck | 138.284.508 | 1.014.934 | 4.168 | 199.292 | 36.348 |

Em cada grupo de `clock.err`, use `request_us`, `grant_us - request_us`, `reply_us - grant_us` e `wall_us`. A admissão externa aguardou 44.433.877, 46.987.840, 49.596.121 e 47.806.508 µs ao todo, respectivamente, nas quatro séries instrumentadas. Essa espera ocorre antes de iniciar cada processo supervisionado e entra no tempo total. A janela de 24 leituras do supervisor começa dentro dele. A preparação permanece a frio. O maior tempo na GPU foi 38.654.946 ns em `memcheck`.

Os 276 relatórios do Compute Sanitizer identificaram o processo filho. Nenhum apresentou diagnóstico inesperado, risco de corrida ou vazamento. Todos os envios concluídos registraram `live=0`. Nas cinco séries, o pico de RSS foi de 590.630.912 bytes, a RAM disponível nunca ficou abaixo de 16.177.627.136 bytes e o pico de RAM fixada amostrada foi zero. O mínimo livre em disco foi 72.219.910.144 bytes. A cobrança global de VRAM chegou a 1.448.148.992 bytes e o mínimo livre foi de 7.137.591.296 bytes. Os sensores do sistema incluem outros processos. O pico amostrado de RSS difere da cobrança do cgroup do filho.

## Tempo e memória no M1

O teste usou alimentação externa, macOS 27.2 e Xcode 27.1. A compilação no disco USB levou 72 s para o consumidor em modo otimizado e 13,18 s para o supervisor. Essas etapas ocorreram antes da medição do consumidor. Os quatro modos produziram 69 registros cada.

| Modo | Tempo do consumidor em µs |
| --- | --- |
| Normal | 7.287.315 |
| Validação de shaders | 5.735.575 |
| Balanço de recursos | 5.674.543 |
| Medição das margens | 5.666.178 |

Na quarta execução, o maior intervalo entre submissão e conclusão foi 1.299 µs. Os picos foram de 33.275.904 bytes de RSS e 2.506.752 bytes no dispositivo. A reserva viva, o aumento observado e o preço máximo coincidiram em 2.113.536 bytes. A liberação retornou à base. Os menores valores disponíveis foram 11.929.271.664 bytes de memória do sistema e 12.882.395.136 bytes de margem do conjunto recomendado. A memória é unificada. Os picos de RSS e do dispositivo não se somam.

A auditoria conferiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões de supervisão. Os 15 controles íntegros e as 15 falhas isoladas deram as respostas esperadas. As verificações de histórico passaram nas três larguras. A ordem das passagens, a residência de arquivos e os diferentes mecanismos de transporte impedem atribuir a diferença entre os tempos totais exclusivamente às placas.

## O que interrompeu as outras tentativas

As [tentativas complementares](<POR-01-ensaios.txt>) registram cada execução isoladamente. Os casos incompletos ficam fora das séries aceitas. O [histórico das nove interrupções](<POR-01-rtx.md#diagnósticos-e-interrupções>) e as sondas iniciais continuam disponíveis.

| Revisão | Execução | Envios completos | Desfecho |
| --- | --- | --- | --- |
| `60c41ebc` | init-eager | 69 | Vetor completo, anterior à mudança do módulo. |
| `60c41ebc` | racecheck-eager | 35 | Prazo esgotado durante a preparação do envio seguinte. |
| `60c41ebc` | racecheck-pages | 0 | Primeiro envio fora do prazo. |
| `60c41ebc` | racecheck-quiet | 27 | Prazo esgotado na preparação do 28º. |
| `60c41ebc` | racecheck-cool | 32 | Recuo externo por RAM ou pressão antes do envio seguinte. |
| `e8eb43bd` | opt1/rtx | 69 | Vetor completo em 130.747.425 µs ao mudar a otimização do compilador do driver. |
| `e8eb43bd` | opt1/racecheck | 0 | Falha do escopo de execução no primeiro envio. A proposta de alterar a otimização foi retirada. |
| `0548e06b` | clock/pressure-initcheck | 4 | O grupo acumulou 123.720 µs de pressão entre leituras. O supervisor interrompeu o 5º processo antes da primeira chamada instrumentada. |

O último caso atingiu a regra de [pressão do grupo](<../../../crates/driver/src/capacity/pressure.rs>) de 50.000 µs. Preservamos esse limite, as 24 leituras disponíveis para um pedido único, o teto de 384 MiB do filho e a proibição de swap. Cada coleta nova exigiu uma admissão nova. Uma interrupção sob pressão continua sendo possível mesmo com o módulo menor.

## Cobertura e limites dos diagnósticos

Os [programas externos](<POR-01-diagnostic-sources.txt>) têm controles independentes de acesso, vazamento, inicialização, concorrência e sincronização. Em cada par da RTX, o caso íntegro termina com código 0 e a falha induzida com 77 e o respectivo diagnóstico. A sonda de acesso desalinha uma leitura dentro de sua própria reserva. Cada contexto é privado. O programa exercitado nas séries completas é o consumidor `check_clock` com o supervisor de referência.

Em `memcheck`, cada contexto pede uma vez o símbolo ausente `hc_not_exported`. O driver exige o retorno 500 de `cuModuleGetFunction`. Esse é o único diagnóstico aceito em cada relatório. A [verificação](<../../../scripts/clock_sanitizer.py>) lê o conteúdo inteiro, o processo instrumentado, as versões e o inventário. A saída de uma ferramenta que terminou antes da primeira chamada não serve para aprovar o lançamento.

Cada thread ativa do kernel de histórico recebe uma linha de 2.048 bytes. O índice global determina a região de saída. A marca de dono combina índice e largura. A [validação de lote](<../../../crates/driver/src/device/probe/batch.rs>) compara as guardas, a entrada, o dono e a conclusão. O contador em Metal usa `hc_draws_v1`. A marca final identifica o dono esperado da linha. Ela não enumera todas as escritas intermediárias. Os controles isolados demonstram a detecção das falhas exercitadas.

## Reproduzir e conferir

Para coletar novamente, seguir a [receita](<../../engineering/native-clock-profiles.md>) com uma placa de cada vez. Na RTX, a execução de referência e as quatro ferramentas usaram afinidade `taskset -c 4,6,10,12` e alimentação externa. O monitor externo do host também encerra sua própria carga sob pressão. O [anexo CUDA](<POR-01-clock-cuda.txt>) guarda a construção, as séries e os cinco pares de controles. O [anexo Metal](<POR-01-clock-metal.txt>) guarda o manifesto, os modos do consumidor, o balanço, a auditoria e os pares de controles no M1. Os anexos são objetos JSON de linhas com os terminadores preservados. Os caminhos privados, nomes de máquina e identificadores locais de processo foram substituídos. Os números dos filhos seguem a ordem dos envios.

Para reler sem GPU, aponte `SRC` para a pasta absoluta destes anexos e `OUT` para uma pasta externa nova. Use uma cópia Git limpa da revisão técnica. Confira sua identidade por uma origem confiável. O [PR 245](https://github.com/frederico-kluser/ai-fantasy/pull/245) contém a revisão antes do squash. Em um clone com o remoto do projeto, use `git fetch origin refs/pull/245/head` para obter seus objetos. O procedimento não executa arquivos do anexo.

```bash
export REV=0548e06b763a6556bfbaac02f3941172f66c6ded
set -eu
python3 -IB - "$SRC" "$OUT" <<'PY'
from pathlib import Path
import hashlib, json, re, sys

src, dst = map(Path, sys.argv[1:])
dst.mkdir(mode=0o700)
for suffix, expected in [
    ("clock-cuda", "36212f461df703b01557e1f6715d6d87592b8b9fee0f4d5fd00d4710745b6a85"),
    ("clock-metal", "109e7805dc1e9a8d9db37e8f7e897007526ff6e5fd15d1d2fbe7959c1ede930a"),
    ("ensaios", "4c79f805aee68a8d60fd92d5b68cfed128da6e0c9484d6958914f0a129205a35"),
]:
    data = (src/f"POR-01-{suffix}.txt").read_bytes()
    if len(data) > 4 << 20 or hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(suffix)
    base = dst/"tentativas" if suffix == "ensaios" else dst
    for name, lines in json.loads(data).items():
        if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_./-]+", name) or ".." in name:
            raise ValueError(name)
        file = base/name
        file.parent.mkdir(parents=True, exist_ok=True)
        with file.open("xb") as output:
            output.write("".join(lines).encode())
PY
python3 -B scripts/clock_profiles.py "$REV" "$OUT/m1" "$OUT/rtx"
for tool in racecheck memcheck synccheck initcheck; do
    python3 -B scripts/clock_sanitizer.py "$tool" "$OUT/$tool" "$OUT/m1" "$OUT/rtx"
done
python3 -IB - "$OUT" <<'PY'
from pathlib import Path
import re, sys

sys.path.insert(0, str(Path("scripts/metal").resolve()))
import record

root = Path(sys.argv[1])
metal = root/"m1"
logs = {str(p.relative_to(metal)): p.read_text() for p in metal.rglob("*")
        if p.suffix in (".txt", ".log")}
record.controls(logs)
for job, signal in [("access", "misaligned"), ("race", "WAW hazard"),
                    ("init", "Uninitialized"), ("sync", "Invalid arguments"),
                    ("leak", "Leaked 4 bytes")]:
    for kind, code in [("clean", "0"), ("negative", "77")]:
        folder = root/"pairs"/f"{job}-{kind}"
        report = (folder/"detector.log").read_text()
        trace = (folder/"supervisor").read_text()
        assert (folder/"status").read_text().strip() == code
        assert (signal in report) == (kind == "negative")
        assert "critical=false" in trace and "cleanup=[0, 0, 0, 0]" in trace
        assert "decision: Admit" in trace and "Retreat(Requested)" in trace
        assert 0 < int(re.search(r" us=(\d+)", trace)[1]) <= 100000
print("Controles isolados conferidos no M1 e na RTX")
PY
```
