# Corpo, emoções e lembranças do morador

[NPC-01](<society-dag.md#npc-01>) · [API Rust](<../../crates/engine/src/resident.rs>) · [Regra de GPU](<../../kernels/src/history/resident.rs>) · [Relógio](<native-timeline.md>)

## Plano de testes

1. Atravessar seis horas sem comer. Comparar um salto com o mesmo intervalo dividido após um segundo. Conferir os restos, a pausa e um relógio com mais de 32 bits.
2. Causar cada uma das dez emoções e recuperar os níveis durante o sono. Conferir a pressão, as linhas de base e a preservação dos dez traços. Comparar também uma continuação em cortes irregulares.
3. Apresentar as mesmas percepções a dois moradores. Inverter as linhas de entrada, comparar a lembrança, o sinal de tensão e a reação individual. Recusar uma cópia repetida e um intervalo negativo.

## Chamada pelo jogo

O responsável pela simulação guarda um `Resident` privado por pessoa. A abertura recebe ID, segundo de origem e traços bipolares entre −10.000 e 10.000. Os déficits começam zerados. O primeiro avanço calcula as curvas na GPU, mesmo que o relógio fique parado.

```rust
use hermeneutic_core::{LocalGpu, clock::Clock, resident::*};

fn repousar(gpu: &LocalGpu, anterior: &Resident, corte: &Clock)
    -> Result<Vec<Resident>, ResidentError>
{
    let intervalo = anterior.during(Activity::Sleep);
    gpu.advance_residents(&[intervalo], corte, &[], 64)
}
```

Use o relógio confirmado de `Tick::clock` e a atividade realmente cumprida no trecho. Faça um corte quando a atividade mudar ou chegar uma percepção. A operação devolve um lote novo na ordem de entrada e preserva a origem se alguma linha falhar. Cada linha é uma continuação independente. O lote admite de 1 a 1.025 linhas. O jogo mantém a identidade e o ramo de cada continuação.

`Perception` representa a interpretação já resolvida pelo motor. O coordenador fornece as cópias em ordem estável. Uma cópia registra destinatário, fonte reconhecida ou desconhecida, assunto, sinal, importância, fidelidade e instante de recebimento. Uma fala renderizada pela LLM não é uma percepção. Resolver quem ouviu uma conversa e gerar essas cópias pertence a [FAL-02](<society-dag.md#fal-02>).

## Continuação individual

- Os quatro [déficits corporais](<village-needs.md>) mantêm pontos e restos de 1/3.600 de ponto. A fome cresce 250 por hora. O cansaço sobe 300 em vigília ou cai 900 durante o sono. Sede e higiene crescem 360 e 125. O limite é de 10.000 pontos. Passar tempo numa atividade de alimentação não comprova consumo. O desconto exige o recebimento da porção em MER-02.
- As [bases emocionais](<../architecture/simulation-model.md#52-emoções>) usam humor e sociabilidade para alegria, humor para tristeza, coragem para medo e temperamento para raiva. Os demais traços ficam disponíveis para decisões futuras. A recuperação não muda os traços.
- O cálculo segue a [curva da vila](<village-emotions.md>) e os [sinais da implementação anterior](<../../kernels/src/disposition/affect.rs>). Conserva origem e idade efetiva em meios segundos para evitar erros de arredondamento ao pausar. A surpresa tem meia-vida de 15 minutos, o tédio de duas horas, as demais emoções de seis horas e a pressão de um dia. O sono dobra a velocidade de recuperação em relação à espera. Após 14 meias-vidas o desvio é inferior a um ponto.
- A força da percepção é o produto da importância pela fidelidade dividido por 10.000, com truncamento inteiro. Só a GPU aplica as cópias do próprio morador. Um lote admite até oito cópias para o mesmo corte. Entregue juntas as cópias de uma pessoa naquele instante. Reenviar para ela após a confirmação produz `Duplicate`. Uma pausa sem nova percepção conserva as curvas.
- A janela pessoal retém as oito impressões mais recentes. Um apelido só é único no par destinatário e instante. A janela não substitui o arquivo completo de eventos do mundo. A continuidade de cenas ou o salvamento do estado social não fazem parte do diário de relógio HCJ1.
- `Tension` é uma pista potencial, separada da causa, da memória e da intensidade. O consumidor deve aplicar as regras de perspectiva antes de mostrá-la. A resposta inteira é privada. As decisões de objetivo e revisão de plano cabem a NPC-02.

## Transporte e limites

A operação `Resident` na família `History` usa palavras de 32 bits. Tempos e identificadores de percepção de 64 bits têm a metade baixa primeiro. A entrada inicia com pessoa, segundo anterior, corte e atividade. Seguem tabelas com a quantidade antes de cada uma. Uma linha de dez traços é seguida de quatro pares de pontos e resto, zero ou onze pares de origem e idade, cópias lembradas e cópias novas. Uma fonte desconhecida usa indicador e valor zerados. O indicador separado permite reconhecer a pessoa de ID zero.

A resposta tem 57 palavras fixas mais onze por lembrança. A biblioteca confere a identidade, o instante, os limites de campos e a procedência das cópias antes de devolver o estado. As curvas e a seleção de lembranças são da GPU. Os [vetores comuns](<../../eval/native/history.txt>) incluem uma ameaça com fonte desconhecida após uma hora acordado e uma recusa por tempo.

## Lotes mistos

No M1 o compilador indicou que juntar as operações de mapa e estado pessoal na mesma função ultrapassa o limite de desvios. A construção produz [duas bibliotecas](<../../kernels/metal/README.md>) com a mesma entrada e o mesmo formato. Uma resolve `Resident`, a outra resolve as demais operações de história. O transporte separa as chamadas por operação antes da submissão. Um lote só de moradores exige um envio. Um lote misto exige dois. Cada envio tem validação e contabilidade próprias.

`LocalGpu::evaluate` devolve as decisões já verificadas na ordem original. Uma falha de transporte descarta o lote inteiro. As recusas de domínio permanecem associadas às linhas que as produziram. A regra de decisão continua compartilhada com o módulo de história do CUDA.

## Reprodução

Use o [ambiente Metal](<native-metal.md#execução-local>) com margem de memória e uma carga por vez. O [consumidor](<../../crates/engine/examples/check_resident.rs>) confere as larguras 64, 128 e 256.

```bash
cargo test --frozen -p hermeneutic-core --lib resident::
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_resident
target_dir="${CARGO_TARGET_DIR:-target}"
"$target_dir/release/examples/check_resident" "$target_dir/release/hc-guard"
```
