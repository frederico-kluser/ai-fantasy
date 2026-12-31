# Caminhada controlada pelo jogo

## Plano de testes de JOG-02

1. **T1** · Abrir uma tentativa com a rota do plano de refeição. Pedir avanço
   até depois da chegada e pausa durante o percurso. Preservar uma ação
   pendente, o instante do corte, os eventos futuros e o próximo sorteio.
2. **T2** · Confirmar uma chegada atrasada ou porta trancada. Consumir o
   tempo de caminhada uma vez e conferir a fadiga e a fome, inclusive os
   restos. Reenviar a resposta e comparar todos os bytes e o diário.
3. **T3** · Reabrir a caminhada pendente e a resolvida. Recusar conflito,
   ramo, revisão, ID, retrocesso e dados corrompidos. Conferir as três
   larguras, cinco geometrias e as recusas intercaladas no dispositivo.

## Como usar a tentativa

[JOG-02](<society-dag.md#jog-02>) liga o [plano de refeição](<native-planning.md>) ao [contrato do jogo](<../../crates/engine/src/game.rs>), ao [relógio](<native-timeline.md>) e ao [diário](<native-journal.md>). A [API](<../../crates/engine/src/walk.rs>) acompanha uma caminhada de cada vez, desde uma revisão confirmada até a resposta física.

1. Guarde como origem privada o diário da partida, o morador daquele instante, o plano com itinerário e a chave da tentativa. Em `ActionKey`, informe o ramo do jogo, a revisão do diário de origem e um ID de evento inédito no diário. O coordenador mantém a versão autorizada do ramo e apresenta a mesma origem ao reabrir.
2. Peça `WalkSession::issue` e entregue ao jogo o `PendingWalk` retornado por `request()`. A chave permanece a da emissão mesmo depois de novas pausas. O pedido leva ator, destino, instante de partida e duração da rota escolhida pela GPU.
3. Use `advance` para avançar até um limite com interrupção em um segundo absoluto. A GPU para no primeiro entre limite, interrupção e chegada estimada. Em empate, a espera pelo jogo prevalece sobre a interrupção e esta prevalece sobre o limite. Use `u64::MAX` como interrupção se só interessarem o limite e a barreira física.
4. Envie a resposta física a `confirm`. Confira `outcome()` e o novo `plan()` antes de prosseguir. `person()` contém o estado corporal atualizado e `journal()` contém os cortes e os sorteios. A espera em tempo real não tem efeito.

```rust
use hermeneutic_core::{
    LocalGpu,
    game::WalkReply,
    walk::{WalkFailure, WalkSession},
};

fn receber(gpu: &LocalGpu, sessao: &mut WalkSession, resposta: WalkReply)
    -> Result<(), WalkFailure>
{
    sessao.confirm(gpu, resposta, 64)?;
    Ok(())
}
```

### O que uma resposta comprova

| Observação de `WalkOutcome` | Quando vale | Consequência |
| --- | --- | --- |
| `Arrived` | Na chegada estimada ou depois, inclusive com atraso | A pessoa chegou ao lar. Pode pedir a porção atribuída. |
| `Blocked` | Durante o trajeto, inclusive com atraso | O ator continua no último local confirmado, sem afirmar que chegou à casa ou que viu a porta. |
| `DoorLocked` | Na chegada estimada ou depois | O ator alcançou a porta. Sabe que ela está trancada e reconsidera o plano nesse local. |

`DoorLocked` amplia o contrato de JOG-01. Consumidores que tratam todos os casos de `WalkOutcome` devem reconhecer essa observação. O horário sozinho não identifica a causa. A versão atual não recebe coordenadas intermediárias de uma estrada. Um bloqueio preserva o último local conhecido. Na estrada ou à porta, o morador pode procurar comida localmente ou pedir ajuda com base nas próprias lembranças.

A simulação usa `Activity::Work` nos intervalos efetivamente percorridos. Fome e fadiga acumulam também os restos. Ao confirmar uma chegada 45 segundos após a partida, um morador com fome 1.500 e fadiga 1.800 passa a 1.503 mais 450/3.600 e 1.803 mais 2.700/3.600, respectivamente. Uma intenção de refeição não reduz a fome. A atribuição da porção fica intacta até confirmação separada de consumo em [MER-02](<society-dag.md#mer-02>).

A emissão também compara o estado privado completo do morador com a origem da intenção. Dois moradores de ramos diferentes podem ter o mesmo ID, instante e fome, mas memórias distintas. Essa divergência impede abrir a tentativa. Durante a caminhada, o corpo pode evoluir normalmente.

### Confirmação única

A estimativa interrompe o avanço enquanto a ação aguarda resposta. A pendência fica em HCW1. Um prazo estimado no relógio poderia resolver uma chegada antes da tentativa física. Por isso, o evento independente de conclusão só entra em RIT-01 depois que a GPU aceita o retorno. Ele usa o ID da tentativa, a partida original e o instante informado pelo jogo. O diário conserva as demais pendências e processa as que vencerem nesse trecho. O evento de conclusão consome um sorteio.

O contrato confere ramo, revisão, ID e partida. A [regra do dispositivo](<../../kernels/src/history/walk.rs>) recusa observações anteriores ao corte confirmado e chegadas impossíveis. Se a tentativa terminou, a GPU distingue repetição idêntica de conflito pelo desfecho e pelo segundo informado. A repetição devolve a intenção já registrada sem novo evento, sorteio, avanço corporal ou alteração nos bytes salvos. Uma resposta conflitante recebe `Refusal::Conflict`. A biblioteca só publica a transição depois de confirmar todos os seus componentes.

O diário admite até 256 comandos, contando os da origem. A sessão reserva o último para a resposta. A agenda do relógio admite até 16 eventos por vez, incluindo o evento de conclusão. Guarde uma vaga para esse evento se houver outras ações pendentes. Cada sessão acompanha um único pedido. O consumidor conserva o registro por ramo e reconduz reenvios à sessão já emitida, inclusive após reiniciar o jogo.

## Persistência e reabertura

Use `save` para gravar um fluxo privado ou `publish` para publicar uma geração sob nome novo em Unix. Guarde o último arquivo confirmado. Na reabertura, passe a `WalkSession::reopen` a mesma origem de confiança. Uma ação pendente e uma resolvida usam o mesmo [formato HCW1](<../../crates/engine/src/walk/storage.rs>). A biblioteca compara todos os bytes da origem, reabre o diário HCJ1 na GPU, reaplica as entradas da caminhada e compara o resultado integral. O arquivo complementa uma origem preservada, portanto não basta sozinho para reconstruir o mundo.

As palavras usam a ordem little-endian. O limite de leitura é 769.112 bytes mais uma sondagem contra excesso.

| Parte | Conteúdo |
| --- | --- |
| Origem | Oito bytes `HCW1LE\r\n`, ramo, revisão e ID de 64 bits, estado privado e plano com o itinerário, HCJ1 da emissão e seu comprimento de 32 bits |
| Entradas | Quantidade de 32 bits e até 256 comandos de 20 bytes. Cada avanço registra o código zero, limite e interrupção de 64 bits. Cada confirmação registra o código do desfecho, instante e um campo de 64 bits zerado. |
| Recibos | HCJ1 atual, estado privado e plano resultante |
| Fecho | Soma FNV-1a de 64 bits dos bytes anteriores |

Cada estado e plano vem precedido de sua quantidade de palavras de 32 bits. O estado contém a continuação de NPC-01, incluindo traços, níveis, bases, tensão e lembranças individuais. O plano registra a decisão, o alvo, a casa, o acesso e a porção. Uma caminhada também registra a origem, o destino, os instantes e os IDs de rota. A soma detecta dano acidental. A autenticidade do autor e a escolha da geração vigente dependem do armazenamento de confiança. Uma consulta à origem ou uma falha de replay deixam a versão anterior intacta.

## Transporte e reprodução

A regra `Planning` mantém os modos 0 a 2. No modo 3, a entrada traz partida, previsão, corte atual, limite e interrupção em segundos de 64 bits, com a parte baixa primeiro. A resposta contém o modo, o motivo da pausa, o corte escolhido e o indicador de avanço. No modo 4, os três primeiros instantes vêm seguidos de duas observações, a gravada e a recebida. Cada uma leva tipo e segundo. Os códigos de 0 a 3 representam ausência, chegada, obstáculo no trajeto e porta trancada. A resposta contém modo, observação aceita e indicador de reenvio. O modo 5 usa o formato de revisão de NPC-02 para uma estrada bloqueada e preserva o local de origem.

O [consumidor de aceite](<../../crates/engine/examples/check_walk.rs>) grava duas gerações por largura em uma pasta nova `hc-walk-<pid>` dentro de `HC_WALK_DIR` ou do diretório temporário. Ele reabre cada arquivo e verifica os mesmos bytes nas larguras 64, 128 e 256. Os lotes mistos de 1, 31, 32, 33 e 1.025 linhas conferem pausas e respostas. Para executar a prova física, siga o [perfil Metal](<native-metal.md#execução-local>) e reserve uma carga por vez.

```bash
cargo test --frozen -p hermeneutic-core --lib -- walk:: planning:: journal:: resident::
cargo test --frozen -p hermeneutic-core --test game
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_walk
target_dir="${CARGO_TARGET_DIR:-target}"
"$target_dir/release/examples/check_walk" "$target_dir/release/hc-guard"
```
