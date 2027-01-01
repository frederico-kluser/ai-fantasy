# FAL-03

Perfil gpu

Na revisão `63408ed28aaae4fa91387eb535dad5908be877ed`, sobre `d1cfde962b29386a446ea090666b347f15f4ddd4`, o [consumidor de fiado](<../../../crates/engine/examples/check_credit.rs>) executou a [ficha](<../../engineering/society-dag.md#fal-03>) no Apple M1 de 16 GiB. A [regra de confiança](<../../engineering/native-credit.md>) segue o [ADR 0098](<../../architecture/adr/0098-witnessed-credit.md>).

- T1 · O morador 7 prometeu pagar 10 no segundo 22.000. No vencimento o caixa ainda tinha 260 e o comprador 250. A quitação levou os saldos a 270 e 240. Uma venda à vista, outra pessoa falando e uma quitação futura receberam Invalid, Conflict e Time.
- T2 · No segundo 22.001 a testemunha 8 recusou novo fiado, com confiança −3.000. O medo aumentou e a memória registrou o evento 12. O pagamento no prazo resultou em +1.000 e aceite. A quitação tardia preservou a recusa mesmo com a dívida zerada.
- T3 · Fragmento para 9, ausência para 10 e consulta do 8 no local 77 conservaram confiança zero e aceite, sem cópia pessoal. Os três resultados privados foram idênticos com dívida paga no prazo ou em aberto.

## Prova física

Cada execução confirmou 183 despachos de história nas larguras 64, 128 e 256. Por largura foram 52 linhas individuais, quatro grupos de quatro moradores e lotes de 1, 31, 32, 33 e 1.025 linhas. As 3.570 linhas incluem 1.131 recusas esperadas. A mesma resposta da testemunha reapareceu sem acumular a penalidade. Os tempos incluem a supervisão e o transporte.

| Modo | Total em µs | Controle |
| --- | --- | --- |
| Comum | 11.147.535 | Vetor de referência e ordem das respostas |
| Instrumentação | 13.659.066 | Validação de shaders confirmada em cada despacho |
| Balanço | 9.252.463 | Nenhum objeto próprio pendente |
| Medição | 9.963.357 | Retorno do uso do dispositivo à base |

O RSS combinado máximo nas autorizações foi de 32.194.560 bytes. A menor estimativa disponível foi de 13.131.862.507 bytes. O dispositivo indicou pico de 2.506.752 bytes, margem mínima de 12.882.395.136 bytes e buffer vivo de até 2.113.536 bytes. A variação máxima de 2.113.536 bytes ficou dentro da reserva máxima de 2.113.536 bytes. O maior intervalo entre submissão e conclusão foi de 5.653 µs. A autorização final levou até 373.500 µs.

O controle cumulativo confirmou 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e 15 pares de casos íntegros e negativos de VRM-08. A [regressão no Linux](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53080281919/job/164368161108) aprovou 1.380 testes e cobriu 198 de 221 linhas novas. A revisão do PR acrescentou apenas o estado da ficha ao código ensaiado. A primeira execução local havia incluído o teste de recusa da resposta adulterada antes da correção. A repetição da regressão no Mac foi interrompida por pressão de memória.

## Tentativas e limites

O teste de transporte falhou antes do suporte à operação 4. A revisão encontrou e reproduziu duas classes de resposta inconsistente, quitação incompatível com o recibo e troca de ato sem notícia. A adaptação para AIR retirou uma anotação de intervalo incompatível e preservou a saturação. A biblioteca Metal `trade` incorporada tem SHA-256 `9c068a9eb630b216f3e68cdaab74fb4b1571c571c6d1d564427add685b7d42b8`.

A primeira análise Clippy em Linux foi interrompida por pressão de memória no host. Uma nova admissão concluiu a análise. As duas construções frias de `history` detectaram a mudança da fonte de comércio em relação ao manifesto anterior. A conferência de ABI e a comparação dos artefatos reproduziram os mesmos 1.023.109 bytes de PTX com SHA-256 `31316e662ee213b5de20768e27205866c3ca16e79ec6ccdd9c576daecdea4a1e`. A execução física na RTX continua pendente.

A primeira medição no M1 parou antes do primeiro despacho. Houve uma autorização, seguida de Transport(Worker) e da leitura de 65% de memória disponível. Na segunda tentativa, a disponibilidade caiu de 78% para 52% durante a compilação. A admissão foi recusada antes do envio. O coletor passou a aguardar a recuperação entre compilações e antes da execução, mantendo as mesmas verificações. O anexo preserva as tentativas. A tabela considera a medição completa após nova admissão na mesma revisão.

A prova mede uma obrigação por vez. O coordenador relaciona pergunta, recibo e leitor no mesmo ramo. A pessoa precisa ter ouvido a pergunta de compra e consultar o registro no balcão. A regra não difunde rumores nem soma o histórico de várias dívidas.

## Reprodução

O [anexo](<FAL-03.txt>) com SHA-256 `ca1dde4218bc4ae14c5c763c472ef5b8939cf2094c6d26697ee5c77ddf78fb37` reúne ferramentas, revisão, vetores, medições e controles. Em cópia limpa da revisão ensaiada, prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Extraia do anexo as seções `ids`, `ready.sh`, `qualify.sh`, `credit.py` e `margins.py` em uma pasta vazia fora do projeto. Exporte o caminho absoluto em `D` e rode `bash "$D/qualify.sh"`. Para repetir após a integração, referencie a base da primeira linha de `ids` onde os coletores consultam `origin/main`. Repita `cargo test --workspace --frozen` e, em Linux x86-64, a [construção de history](<../../engineering/native-module.md>) com `cargo xtask ptx DESTINO history` em dois destinos novos.
