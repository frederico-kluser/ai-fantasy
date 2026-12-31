# Piloto anual da vila no Apple M1

[Contrato do piloto](<native-migration.md>) · [Perfil Metal](<native-metal.md>)

## Plano de testes antes da implementação

1. Compilar as entradas Rust de fundação e continuação em duas raízes. Recusar fonte divergente, assinatura inválida e geometria incompatível. Conferir que o supervisor admite apenas lotes alinhados e limitados, recusa respostas incompletas e protege os pedidos e as guardas.
2. Conferir na placa os dados do [piloto](<../../crates/engine/examples/check_pilot.rs>) para as doze combinações de tamanho e regime e três larguras. Comparar os registros com o acervo congelado. Examinar um mundo desde a fundação, os moradores, as escolhas e as contas antes e depois da crise. Exigir o mesmo futuro após observar.
3. Salvar e reabrir uma revisão, seguir até o dia 365 e comparar com a execução direta. Alterar a semente, variar o lote e recusar arquivo adulterado, receita inválida ou GPU ausente sem publicar saída parcial. Manter a supervisão e os limites do M1. Registrar limites e tentativas separadamente do aceite da fila.

O teste de uso segue a sequência `new`, `read`, `next` do [observador](<../../crates/engine/examples/village.rs>). O comando padrão escolhe Metal no Mac. O pedido explícito de CUDA deve falhar antes da execução no Mac. No Linux, preservar o perfil de referência e a opção `--local-cuda`. Repetir também as 64 receitas com cotas aceitas, 12 recusas e 46 continuações de [check_quotas](<../../crates/engine/examples/check_quotas.rs>). Cada recusa precisa de uma resposta do supervisor que a distinga de uma falha de infraestrutura.

Uma revisão da primeira coleta encontrou que a resposta genérica de erro também podia representar guarda corrompida. Antes da segunda coleta, exigir uma marca própria de recusa no campo de conclusão, com a mesma palavra de proprietário. Uma linha sem marca, uma guarda corrompida em outra linha ou bytes excedentes na transmissão devem falhar na verificação mesmo em lotes recusados.

## Gerar e observar a história

No Apple M1, use a [cadeia de compilação Metal](<../../kernels/metal/README.md>) e as [margens de memória](<native-metal.md#supervisão>). Execute os comandos em sequência na raiz do projeto. O teste escreve dois arquivos privados em uma pasta nova. O primeiro contém a vila com 181 dias. O segundo contém o ano obtido depois da reabertura. A comparação inclui os bytes de todo o diário.

```bash
set -e
export PATH="$(dirname "$(rustup which rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
cargo build --release --frozen -p hermeneutic-driver --bin hc-guard
cargo build --release --frozen -p hermeneutic-core --example village --example check_local_village --example check_quotas
bin=target/release
save=$(mktemp -d)
"$bin/examples/check_local_village" "$bin/hc-guard" "$save/annual"
"$bin/examples/check_quotas" "$bin/hc-guard" kernels/probe/reviewed
```

Para explorar uma receita, use o [consumidor de terminal](<../../crates/engine/examples/village.rs>). Os argumentos de `new` são população, regime, duas palavras da semente, dias completos e arquivo de destino. Os regimes são `quiet`, `routine`, `fair` e `crisis`. O índice 120 corresponde ao 121.º dia. A consulta identifica a pessoa e o lar por número a partir do zero. O comando `next` recebe o total de dias desejado. Mantém o arquivo anterior intacto e recusa um destino ocupado.

```bash
village() { "$bin/examples/village" "$bin/hc-guard" kernels/probe/reviewed "$@"; }
village new 300 crisis 773300 7703 0 "$save/birth.hc"
village next "$save/birth.hc" 120 "$save/before.hc"
village read "$save/before.hc" home 0
village read "$save/before.hc" person 0
village next "$save/before.hc" 121 "$save/after.hc"
village read "$save/after.hc" day 120
village read "$save/after.hc" home 0
village read "$save/after.hc" person 0
village next "$save/after.hc" 365 "$save/end.hc"
village new 300 crisis 773300 7703 365 "$save/direct.hc"
cmp "$save/end.hc" "$save/direct.hc"
cmp "$save/end.hc" "$save/annual/day-365.hcv"
```

Para manter a semente e mudar apenas o regime, gere os outros três anos em arquivos novos.

```bash
for regime in routine quiet fair
do
  village new 300 "$regime" 773300 7703 365 "$save/$regime.hc"
done
```

## Como o motor decide

- [Fundação](<../../kernels/src/village/foundation.rs>) distribui moradores pelos lares. A receita padrão usa um lar por quatro pessoas, com arredondamento para cima. O sorteio de rotação depende da semente. As cotas alternativas limitam famílias, idades, emprego e recursos.
- [Calendário](<../../kernels/src/village/calendar.rs>) determina os turnos e a presença. Em `crisis`, o dia de perda, as duas mortes e a reunião com 60 pessoas são eventos programados do cenário.
- [Escolhas](<../../kernels/src/village/contacts.rs>) atribuem pesos inteiros aos contatos possíveis. Um participante tem peso 2 e recebe mais 2 se for filho do agente. A tarefa pendente tem peso base 5. Há também a opção de ficar sem contato. O sorteio Philox usa semente, dia, agente e finalidade. A primeira dupla aceita ocupa os dois participantes. Uma proposta posterior que exige algum deles fica sem atendimento.
- [Memória](<../../kernels/src/village/memory.rs>) registra a experiência de cada pessoa. O [livro de contas](<../../kernels/src/village/ledger.rs>) liquida uma compra se houver comida e dinheiro. O piloto só publica a vila após conferir o dinheiro, as refeições, a ocupação dos lares, os turnos e os encontros.

## Contrato da biblioteca

Use [LocalGpu](<../../crates/engine/src/local/village.rs>) para chamar `villages`, `reopen`, `reopen_villages` e `advance`. Um lote aceita até 64 fundações ou reaberturas e até 32 continuações. Cada vila começa com 100 a 300 pessoas e termina em até 365 dias. Um resultado `VillageBatch` expõe a contagem e visões imutáveis. A reabertura reproduz a receita na GPU e compara o estado antes de confiar nos bytes. A continuação executa o intervalo adicional.

No Metal o supervisor controla uma operação por vez. Os comandos 12 e 13 usam um grupo de 64, 128 ou 256 threads por vila. O limite do quadro é 16 MiB. O processo pai acompanha o filho durante a cópia e exige confirmação final. O adaptador verifica a integridade das entradas, as guardas e a propriedade das linhas. Uma única linha recusada impede a entrega de todas. O caminho CUDA mantém a relação de erros e a telemetria existentes. Os resultados físicos de uma plataforma valem para o perfil medido.

A [coleta no M1](<../evaluation/2026-12-31-metal-village.md>) documenta o alcance do piloto. Ele funciona sem acesso à rede, modelos ou chave de API. O mês histórico de dois lares e as cenas sociais são cargas separadas. O piloto termina no dia 365 e a simulação de décadas permanece no roteiro.

## Atalho no Mac

`bash kernels/metal/check.sh --village` compila o supervisor e o exemplo, executa a demonstração e informa a pasta privada com os arquivos dos dias 181 e 365. O teste do atalho usa processos substitutos para conferir as opções do Cargo e o destino. O diagnóstico sem argumentos permanece independente.

Para rastrear uma interrupção, defina `HC_METAL_VILLAGE_TRACE=1`. A coleta deve registrar a memória e o tempo nas cinco autorizações de cada solicitação da vila e a causa de eventual falha no pai. Sem a opção, as amostras continuam obrigatórias e o diagnóstico curto permanece. Uma interrupção preserva o arquivo anterior e exige nova chamada explícita.
