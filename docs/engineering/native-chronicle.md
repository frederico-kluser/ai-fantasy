# Reabrir uma vila no meio do mês

## Plano de testes de LIN-02

1. Simular 100 moradores por 30 dias. Abrir o dia 15 no mercado, publicar o corte e retomá-lo em outro processo. Exigir igualdade do histórico individual, saldos, agenda, sorteios e bytes até o dia 30. Recusar dados corrompidos e cortes fora do histórico.
2. Recuperar no dia 15 uma conversa do dia 5 no local 77 sem refazê-la na visita. Verificar a cópia de quem ouviu, a ausência de divulgação a um estranho e a resposta do mercado no dia 15.
3. Abrir o passado a partir do mês concluído. Isolar os registros futuros, comparar uma continuação sem consultas e preservar o original ao criar e avançar outra cópia.

## O mês da prova

A [API de LIN-02](<../../crates/engine/src/chronicle.rs>) acompanha uma vila em crise. Na [receita HCF1](<../../crates/engine/src/chronicle/scenario.rs>), o mercado 42 e a moradia 77 têm ligação nos dois sentidos em 30 segundos. A ocupação atribui o único alimento inicial ao morador 0. Cada dia termina em um múltiplo de 86.400 segundos desde a formação. A semente pertence ao relógio. A receita fixa lugares, horários, participantes e propostas. A GPU resolve a ocupação, as disputas e sorteios, a evolução de cada pessoa, os planos, os encontros e as operações comerciais.

| Dia | Entrada da receita | Registro a conferir |
| --- | --- | --- |
| 5 | Encontro em 77 | 18 ouve 17. Uma visita posterior recupera a cópia. |
| 8 a 9 | Turno de 7 no mercado | Três insumos viram uma porção. O salário sai do caixa. |
| 10 | Pedido de 7 diante de 8 e compra a crédito | O evento 11 identifica a dívida de 100 até o dia 12. O consumo usa a porção comprada. |
| 15 | Novo pedido no mercado | 8 conhecia o pedido inicial. A [revisão do fiado](<native-credit.md>) registra a recusa e a leitura privada da dívida vencida. |
| 20 | Quitação atrasada | A dívida chega a zero. A recusa anterior permanece no histórico. |
| 23 | Outro encontro em 77 | O registro só aparece depois desse dia. |
| 30 | Fim do intervalo de teste | O relógio ainda guarda o pedido do dia 31. |

A atividade de base é espera, com um turno de trabalho. A receita serve para comparar histórias completas com as mesmas entradas. Não mede a sustentabilidade da economia nem a variedade de rotinas da população.

## Consulta e continuação

O coordenador de confiança guarda `Chronicle` e chama `run` até um dia de 1 a 30. Cada revisão contém o corte individual de todos os moradores e as contas. O coordenador usa `on` e `current` para examinar esses dados privados. A pergunta no encontro e a resposta de crédito têm registros separados. A autorização do leitor cabe ao consumidor. Passe a ele apenas a cópia de `witness(dia, local, pessoa)` para a chave autorizada. A ausência de cópia devolve `None`. Consultar um lugar não executa o encontro de novo.

`fork(15)` compartilha somente os cortes imutáveis até o dia 15. Copia o prefixo do [diário HCJ1](<native-journal.md>) com os pedidos pendentes de 20, 23 e 31. O ramo não recebe as resoluções futuras. `advance` publica um novo intervalo somente após a confirmação de todas as operações. Em caso de erro, o corte anterior permanece disponível.

## Arquivo privado HCF1

O [envelope](<../../crates/engine/src/chronicle/storage.rs>) contém a assinatura de oito bytes `HCF1LE\r\n`, dia em quatro bytes, HCJ1 completo e FNV-1a de 64 bits sobre tudo que precede o selo. Os inteiros usam a ordem do byte menos significativo primeiro. O limite é o de HCJ1 mais 20 bytes. O selo detecta danos e não autentica a origem. Use armazenamento de confiança e publique cada geração sob nome novo. Preserve a geração anterior até a confirmação da próxima.

Ao reabrir, a biblioteca confere a data, a contagem, a origem e os comandos antes de submeter o diário. Confere os recibos do relógio na GPU e reexecuta as entradas diárias desde a formação. A versão identifica a receita inteira. Mudar suas entradas ou sua interpretação exige tratar a compatibilidade de arquivos. O custo da retomada cresce com a duração do trecho gravado.

## Reprodução

Execute `cargo test --frozen -p hermeneutic-core --lib`. A [gravação do M1](<../../crates/engine/src/local/history/chronicle.txt>) cobre 98 lotes do avanço direto com semente 91 e largura 64. Cada linha começa com o FNV-1a das palavras de entrada concatenadas em ordem little-endian, incluindo operação e tamanho. As saídas em decimal usam `|` entre registros. Um ID de morador isolado repete o sufixo da linha anterior do mesmo lote. O [teste de transporte](<../../crates/engine/src/local/history/replay.rs>) exige o consumo integral da gravação e falha diante de uma entrada desconhecida. Só a compilação de teste inclui esse leitor.

No [perfil Metal](<native-metal.md#execução-local>), compile o supervisor com `cargo build --frozen --release -p hermeneutic-driver --bin hc-guard`. Execute `cargo run --frozen --release -p hermeneutic-core --example check_chronicle -- "$PWD/target/release/hc-guard"`. O [consumidor](<../../crates/engine/examples/check_chronicle.rs>) transmite o arquivo do dia 15 por um canal privado ao processo filho. Compara os bytes do mês e, separadamente, os moradores, as contas, os recibos comerciais e as conversas de cada dia. A representação de depuração usada entre cópias do mesmo executável fica restrita ao teste.
