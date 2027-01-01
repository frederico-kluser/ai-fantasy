# UNI-02

Perfil gpu

A [visita dirigida](<../../engineering/local-services.md>) cumpriu os três critérios de [UNI-02](<../../engineering/society-dag.md#uni-02>). O teste usa um único vendedor, uma porção pronta e uma agenda sem concorrência.

- T1 · O morador 7 saiu da casa 3 no segundo 10. No mercado percorreu 500 cm por direção e voltou no segundo 34. Na oficina percorreu 600 cm por direção e voltou em 36. Faltando o caminho de volta, a visita foi recusada. A porta fechada, o posto errado e o pagamento tardio também impediram a publicação. O livro de origem ficou intacto.
- T2 · A interdição na ida reteve o comprador no cruzamento 4 durante seis segundos. O encontro passou de 22–25 para 26–29. O pagamento em 30 e a retirada em 31 adiaram o retorno para 38. Bloquear só a volta reteve o comprador no balcão de 27 a 31, após o pagamento em 26. O retorno também ocorreu em 38. A custódia, o lote e os comprovantes coincidiram com os da visita livre. Uma operação duplicada foi recusada.
- T3 · O mercado visível e o oculto produziram a mesma entrega nos três percursos. Só a projeção visível informou o balcão 11. A ausência foi de 24 ou 28 segundos. A compra custou duas moedas. Os saldos finais foram 3 e 12. Uma porção passou ao inventário, nenhuma ficou em custódia e a fome permaneceu em 8.000 pontos. Três linhas inválidas não impediram as duas entradas válidas do lote.

## Tentativas e alcance

Os [testes de transporte](<../../../crates/engine/src/world_map/authored/services/tests.rs>) reproduziram um endereço de volta incompatível, um quadro vazio e uma venda com retirada pendente. O plano anterior falhou ao exigir a interdição na volta. A correção elevou a passagem de 91 para 121 despachos por largura. Os 12 controles de função ausente ou trocada foram rejeitados e o manifesto em ordem inversa passou. A primeira bateria completa no Linux parou por pressão de memória. Após nova admissão passaram 1.709 testes, Clippy, formatação e grafo, com mínimo amostrado de 11.085 MiB disponíveis. Os alvos das duas rodadas foram retirados após conferência.

O primeiro observador de admissão foi substituído pelo Bash 5.3.20 após recusa da expressão aritmética no Bash 3.2. A versão do script e os limites foram mantidos. As duas construções independentes do programa 19 no M1 deram a mesma biblioteca e confirmaram 20 saídas terminais de falha. O ensaio não mede produção, escolha entre lojas, concorrência ou intervenção no trajeto.

A [CI da revisão `2d803a589b0eded2ae675ad02aa4acaa0d17411f`](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53214974957/job/164792217114) passou nas 12 verificações. No Linux o job nativo aprovou 1709 testes Rust com zero falhas e zero ignorados. O host cobriu 28256/31972 linhas e 3547/4658 ramos. A auditoria do PR e do DAG passou também no Linux local. Na preparação do ensaio no M1 passaram 44 testes da compilação, 16 do coletor e 4 do plano.

## Perfil e coleta

A revisão `2d803a589b0eded2ae675ad02aa4acaa0d17411f`, árvore `803843a54fac6cb48247d6307800fbde388a036c`, inclui a base `5dd06920c9faec3cfb939d41b6b632e961cc8883`. O [consumidor](<../../../crates/engine/examples/check_services.rs>) seguiu o [plano](<../../../scripts/metal/plans/services.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-01T23:23:24Z` e `2027-01-01T23:30:49Z` (445 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 82 a 84 com pressão 1. Cada modo completou 363 despachos e 375 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos. O monitor externo acompanhou 17.735 amostras durante 446,012 s, com nível mínimo de 81 e pressão 1.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 19320217 |
| Validação de shaders | 18682428 |
| Balanço de recursos | 18647013 |
| Medição das margens | 18919781 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 91 | 579 / 896 / 5709 | 29750 / 43079 / 390075 |
| História | 1 | 64 | 29 | 583 / 657 / 1175 | 29666 / 42998 / 45216 |
| Sociedade | 5 | 64 | 1 | 443 / 443 / 443 | 28631 / 28631 / 28631 |
| Sociedade | 1 | 128 | 91 | 576 / 692 / 781 | 29438 / 46903 / 56286 |
| História | 1 | 128 | 29 | 579 / 688 / 864 | 29454 / 45716 / 56075 |
| Sociedade | 5 | 128 | 1 | 569 / 569 / 569 | 28869 / 28869 / 28869 |
| Sociedade | 1 | 256 | 91 | 577 / 620 / 720 | 30043 / 38047 / 44970 |
| História | 1 | 256 | 29 | 575 / 662 / 779 | 29406 / 37547 / 43051 |
| Sociedade | 5 | 256 | 1 | 450 / 450 / 450 | 28631 / 28631 / 28631 |

O maior comando durou 5709 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 390075 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 22953984 com teto de 4 GiB e a memória disponível mínima foi 13819057274 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 458752 com teto de 5 GiB e a menor margem foi 12884443136 com piso de 2 GiB. O maior preço de reserva foi 65536, o maior volume vivo foi 65536 e a variação máxima foi 65536. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 30 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `1798c0ca92dc5112fe8f9d65d69d5acf83b00ee9489079e3b732bd49204a131d` |
| Supervisor | `5f9a3a0964efdf3ad7607b070df5ba167d58dc190d025b6f18c7c0ee6344d13a` |
| Consumidor | `14c64c22674fdf4f2cf6d88aa04016aadba26e5c442ed43866f2cd8228ee5aca` |
| Saída comum | `587232df1d88d2d629f4e0fb66214590adcfdc5d311324a57350f300bf41d21e` |
| Registro bruto conferido | `7528fdcf15f826cdc15bbaf0bcf0ac92c88c3c75df70dda9667eb148c4621c52` |
| geography.rs | `4bfe4234754752e182cfda68a5c34cb684c74699f24d5546a5d8761028412f27` |
| geography.metallib | `2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e` |
| services.rs | `fdbc2f1b69f671561c43d6c9701abf24535d10fbb7088265f87e1780d0a86b27` |
| services.metallib | `b9af32c114ac6ef2c1891b502c96c49d381dae6e0365bc7079e73a0a7e4c3212` |
| agenda.rs | `f480523135221c21cd64dd061ca88471d66bba341ed180b2f2bfc98601bf4ccd` |
| agenda.metallib | `856d15d0f280ab93b8b041adb37c001f550e41c332d1baf782569a3294f75af7` |
| appraisal.rs | `d8d46fe3cdd1be613625580a8600bcd67e74fa20e94fec17c0dce4032f17a0fc` |
| appraisal.metallib | `f70f4d3c1c118ba8ae71541399c8113cade059ac9f7adf4312f55f982e37e567` |
| goals.rs | `8e5c29012f298143f4ded724c0e8a718c249da4fd5da11936044a89107221373` |
| goals.metallib | `a35d2070d2859fdee4d0a364df9e2522505ba465815709f6131b3d100fde88aa` |
| pickup.rs | `b07d8f0b5d692bb0bd5e588c75df63183145e6325d0072ff4bef4311a07a67f6` |
| pickup.metallib | `2e5664e024d319f80bfeaa9fdfab3767e558432ca9f8d75fd6d98f6c50a90991` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/253/head` e confira a árvore com `git rev-parse 2d803a589b0eded2ae675ad02aa4acaa0d17411f^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh services "$DESTINO" 5dd06920c9faec3cfb939d41b6b632e961cc8883` e `python3 -B scripts/metal/record.py services "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
