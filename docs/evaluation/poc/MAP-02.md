# MAP-02

Perfil gpu

A [ficha MAP-02](<../../engineering/society-dag.md#map-02>) foi ensaiada na revisão `05997777f879523d4ee65dde140b53ad0e8fda17` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_routes.rs>) usa a API pública de [geração e viagem](<../../engineering/native-geography.md>) e o relógio de RIT-01.

- T1 · A semente zero reproduziu os dois locais com uma construção de 13 vagas em cada um. O primeiro sentido custou 106 segundos e a volta custou 502. A geração de 16 locais distinguiu sementes com metades altas diferentes.
- T2 · Os dados originais e o cenário foram preservados. O percurso de 42 para 0 usou as rotas 9 e 0. Partiu no segundo 10, continuou ativo no 21 e chegou no 22.
- T3 · A consulta inversa sem caminho devolveu Missing. Nos empates a ordem das tabelas não alterou a resposta. Custos e prazos que ultrapassariam 64 bits foram recusados. O caso de 32 rotas percorreu 15 trechos.

## Evidência física

A sequência de referência em cada largura de bloco contém 24 consultas de uma linha, seguidas por lotes de 1, 31, 32, 33 e 1.025 linhas. Nas três larguras, foram observados 87 despachos de história com 3.429 consultas de geografia e nove de relógio. Os tempos totais incluem o supervisor e a comunicação entre processos.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 4.322.092 | 87 despachos de história com resposta conferida. |
| Validação de shaders | 5.591.451 | A instrumentação foi confirmada nos 87 despachos. |
| Balanço de objetos | 4.012.996 | 87 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 4.590.193 | Os 87 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 32.522.240 bytes e a estimativa mínima disponível ficou em 11.585.674.280 bytes. O uso máximo indicado pelo dispositivo atingiu 2.654.208 bytes. A menor margem até o conjunto recomendado foi de 12.882.247.680 bytes. O maior buffer vivo ocupou 2.113.536 bytes, com variação de até 2.113.536 bytes para um teto por carga de 2.113.536 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 1.357 µs e o maior tempo até a autorização final foi de 420.416 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | A reimportação preservou locais, construções, ligações, capacidade e cenário. Geração e carregamento produziram o mesmo prazo para o mesmo caminho. |
| A2 | A GPU respeitou o sentido das rotas e a soma dos tempos. O relógio confirmou o mesmo vencimento no avanço direto e com pausa. |
| A3 | Os lotes mistos de até 1.025 linhas preservaram a identidade e os resultados das linhas vizinhas. As recusas não publicaram valores. |

No host, 13 testes específicos verificaram a reimportação do vetor congelado, as referências e os tamanhos das tabelas, a codificação dos IDs esparsos e tempos de 64 bits, o limite de locais, a continuidade das rotas e o prazo da chegada. A regressão geral registrou 1.398 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Tentativas e limites

O registro inicial, a ponte e o consumidor recusaram a operação ainda ausente. Na revisão do transporte, seis testes adicionais reproduziram a aceitação de prazos, durações, capacidades ou ligações incoerentes. Depois da correção o transporte confere os limites da geração e a soma exata das durações do caminho escolhido pela GPU, inclusive o estouro. As rotas importadas continuam admitindo a faixa positiva completa de 64 bits.

Cada consulta de viagem aceita até 16 locais e 32 rotas dirigidas de custo positivo. A geração produz uma árvore com rotas nos dois sentidos. O itinerário define o prazo para o relógio, sem alterar a localização física no jogo. A avaliação da ocupação e da escassez pertence a MAP-03. A comparação entre Metal e CUDA pertence a POR-01.

## Identidade dos módulos

O módulo Metal de história carregado no M1 tem SHA-256 `df6ce52b1d05b69799e3fa5ea8e59965914961a035c24164444ee351bd0f4ba1`. As duas compilações frias Linux x86-64 produziram os mesmos 50 pares de imagens e manifestos. A comparação com a referência anterior detectou a mudança de insumos. Conferimos fontes, ABI, símbolos, tamanhos e bytes antes de promover as referências. O PTX de história tem 670.521 bytes e SHA-256 `1f9b81adb5f3409912d2cb8daf0c233185f18a58bbf01e0cc30c412c2951595e`. O anexo inclui a comparação com a base e os resumos no destino. Para repetir, use a [receita de módulos](<../../engineering/native-module.md>) com dois destinos limpos e aponte a variável `base` de `ptx-review.py` para o diretório de imagens da revisão anterior. As compilações conferem a reprodutibilidade dos artefatos CUDA. A execução física registrada aqui cobre o M1.

## Repetição

O [anexo](<MAP-02.txt>) possui SHA-256 `c5812a2725739904408bcf60033b518fcfe0f30c39fb070e620bff4ea4b7a214` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para reproduzir o comportamento das viagens, seguir os [comandos de compilação e execução](<../../engineering/native-geography.md#reprodução>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `routes.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
