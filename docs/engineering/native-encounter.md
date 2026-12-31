# Um turno de conversa na agenda

[Critérios de FAL-02](<society-dag.md#fal-02>) · [Contrato da sociedade](<../architecture/adr/0097-living-society.md>) · [Exemplo completo](<../../crates/engine/examples/check_encounter.rs>)

## Do plano à fala

Cada chamada de [`LocalGpu::encounter`](<../../crates/engine/src/encounter.rs>) resolve um turno na GPU. Não exige jogador nem modelo de linguagem. O jogo fornece um lugar, as posições e a oportunidade de falar. O motor decide se alguém fala, o ato, o tom e o que cada um ouve.

1. Reserve duas fases distintas do [relógio](<native-timeline.md>) para a conversa, uma para propostas e outra para interrupções. Use eventos com IDs globais distintos. O recurso zero permite propostas concorrentes. Avance até o vencimento e entregue o `Tick` desse corte uma vez. Cada conversa deve receber apenas as próprias propostas e interrupções nessas fases.
2. Forneça de um a oito participantes com [estado confirmado](<native-resident.md>) e [intenção alimentar](<native-planning.md>) nesse mesmo segundo. O lugar vem do plano. A posição é uma coordenada local em metros inteiros. A ordem fixa os índices da cena, de zero a sete.
3. Defina em `Meeting` a origem da cena em segundos do mundo, um identificador local de fato exclusivo para o ato e o identificador local da comida. O instante da fala é a diferença entre o corte e a origem. Precisa caber em `u32`. O valor `u32::MAX` é reservado nos IDs de fato e assunto.
4. Conserve o registro completo no histórico privado do mundo. Aplique as cópias diretas do mesmo corte juntas em `advance_residents`, uma única vez por destinatário. Depois de uma interrupção, recupere a intenção por `resume(id)`. O plano original conserva o trajeto.

O plano guarda uma cópia privada do morador que o originou. A submissão verifica a igualdade do estado inteiro, inclusive o resto da fome e a memória. Um ramo no qual o mesmo morador desconhece o contato não pode fornecer o plano do outro. A aplicação continua responsável por manter a agenda, o mapa e os planos do mesmo ramo.

## Quem fala

A [regra do dispositivo](<../../kernels/src/history/encounter.rs>) considera até 16 resoluções do relógio. Uma interrupção concedida prevalece sobre todas as propostas. Entre interrupções prevalece o menor ID de evento. Sem interrupção, disputam os presentes com uma proposta concedida e público ao alcance. A precedência segue prioridade decrescente, fome decrescente, menor ID global de pessoa e menor ID de evento. A seleção não gasta outro sorteio. Sem proposta elegível o resultado é `Quiet`.

| Intenção | Condição no mesmo lugar | Ato | Volume |
| --- | --- | --- | --- |
| `AskForFood` | Contato reconhecido a até 1 m | `Request` de ajuda ao contato | Sussurro |
| `SeekFood` | Pelo menos outra pessoa a até 3 m | `Ask` ao grupo | Normal |

O tema é a comida, com intensidade 5.000 em 10.000. Raiva a partir de 5.000 torna o tom agressivo. Na ausência dessa raiva, a pergunta pública e o pedido com medo a partir de 5.000 têm tom neutro. Os demais pedidos têm tom caloroso.

## O que pode ser mostrado

O responsável pela simulação conserva um único `Encounter`. Ocorreu uma fala quando `outcome()` traz `Spoken`, o ID global do evento vencedor e o [ato original](<../../crates/engine/src/scene/dialogue.rs>). O autor e os bits do alvo de `Speech` são locais. `person(slot)` recupera o ID global, incluindo a pessoa zero. Entregue esse ato somente a um apresentador autorizado. Para o personagem, entregue apenas o valor separado `witness(id)`.

- No alcance direto do volume, inclusive para quem escutou um pedido dirigido a outra pessoa, a leitura pode divergir do tom real. Medo de pelo menos 5.000 ou confiança de no máximo −3.000 gera uma leitura agressiva. O ouvinte recebe `Hearing::Direct` e uma percepção de ameaça diante de agressividade, ou de surpresa nos demais casos. A cópia identifica o evento global, o destinatário da cópia, a fonte, o assunto e o segundo do mundo. Tem importância 3.000 e fidelidade 10.000.
- A um metro além do alcance direto, o fragmento traz apenas o instante e o fato locais. Não entrega fonte, assunto, destinatário, tom ou percepção. Use IDs locais opacos e mantenha o índice de fatos sob controle do responsável pela simulação.
- Além dessa faixa, em outro lugar ou para o próprio autor, a escuta é ausente. Um ID fora do elenco não tem vista. Quem está falando ou ouvindo fica ocupado neste turno. Os demais recebem de volta a própria rotina. Interrupção e silêncio devolvem todas as rotinas e não geram cópias.

A API não abre cenas anteriores nem amplia a persistência do relógio. O controle de retomada de cena continua em DT-05. Nenhum pedido transfere alimento, assume dívida ou registra promessa. As consequências sobre confiança e comércio pertencem a [FAL-03](<society-dag.md#fal-03>).

## Formato da regra

`Encounter` é a regra 19 de History. Os campos são palavras `u32`. Instantes absolutos e eventos usam dois campos, primeiro o menos significativo. A confiança usa complemento de dois.

| Parte | Campos em ordem |
| --- | --- |
| Entrada | Operação 0, corte, origem, fato, lugar, comida, fase de fala, fase de interrupção, número de pessoas |
| Por pessoa | ID, lugar, posição, intenção de NPC-02, alvo ou zero, fome, raiva, medo, confiança |
| Agenda | Quantidade e, por resolução, evento, ator, fase, prioridade, concessão e vencimento |
| Saída | Operação 0, corte, instante local, fato, resultado (0 silêncio, 1 fala, 2 interrupção), evento, autor, máscara, ato, tom, assunto, intensidade, volume, objeto e número de pessoas |
| Por pessoa | ID, canal (0 ausente, 1 direto, 2 fragmento), tom percebido, sinal, fonte, assunto, importância, fidelidade, rotina e alvo |

A máscara zero representa o grupo. Objeto ausente numa fala usa `u32::MAX`. A rotina 5 marca ocupação neste turno. Os seis campos privados após o canal são zero sem escuta direta. Uma recusa não publica dados. O adaptador verifica referências e limites de divulgação antes de decodificar, incluindo o recebimento direto pelo alvo de um pedido.

## Reprodução

O [consumidor físico](<../../crates/engine/examples/check_encounter.rs>) cobre três situações.

1. Dois candidatos e uma pessoa ausente concorrem. Permutar as propostas preserva a fala do morador 17 à pessoa zero. Num empate alternativo a pessoa zero pergunta ao grupo.
2. O mesmo sussurro recebe leituras por calma, medo e desconfiança. O teste verifica três cópias na memória, um fragmento e duas ausências por distância e lugar. Confere também a recusa de origens incompatíveis.
3. Uma interrupção concedida devolve sete rotinas. O corte seguinte sem propostas permanece em silêncio.

Os [vetores fixos](<../../eval/native/history.txt>) incluem um pedido, uma interrupção e uma duplicata. O consumidor usa 64, 128 e 256 threads por bloco, casos nos limites de elenco e agenda e lotes mistos de 1, 31, 32, 33 e 1.025 linhas. Respeite a [supervisão do dispositivo](<native-metal.md#execução-local>) e o [protocolo físico](<multiplatform-qualification.md>).

```bash
cargo test --frozen -p hermeneutic-core --lib -- encounter::tests:: planning::tests:: resident::tests::
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_encounter
target_dir="${CARGO_TARGET_DIR:-target}"
"$target_dir/release/examples/check_encounter" "$target_dir/release/hc-guard"
```
