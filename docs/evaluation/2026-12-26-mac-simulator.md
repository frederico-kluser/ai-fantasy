# Kernels da GPU em um simulador no Mac mini

[Proposta que usa este ensaio](<../architecture/adr/0094-mac-functional-check.md>) · [Tabela por módulo](<2026-12-26-mac-simulator.csv>) · [Arnês e saídas](<2026-12-26-mac-simulator.txt>) · [Rodada física de 23/12](<2026-12-23-port-verification.md>)

Em 26/12/2026, os 49 módulos PTX revisados rodaram no Mac mini M1, dentro de um simulador do driver CUDA que executa em CPU. Nas 48 famílias de regras, os resultados foram os mesmos da RTX 4070 Laptop em 23/12. **Nada desta página vale como aceite.** O ensaio responde a uma pergunta só. Um erro de lógica em um kernel apareceria no Mac antes de ocupar a placa? Sim, quando algum caso de referência passa pelo trecho errado.

## O que foi comparado

| Prova | Na placa, até 23/12 | No simulador, em 26/12 |
| --- | --- | --- |
| Referências e permutações de 48 famílias | 345.055 chamadas conferidas | 345.055, nenhuma diferença |
| Entradas perturbadas | 109.304 pares, 69.317 recusas | 109.304 pares, 69.317 recusas |
| Pedido vazio ao lado de um válido | 122 operações | 122 operações |
| Calendário | 18.250 dias e 4.096 cadeias | Os mesmos |
| Limiares de exposição | 16.777.216, SHA-256 `c6db83b2…aadce80e4` | O mesmo resumo |
| Vila de um ano | 16 receitas, 64 reaberturas, 32 continuações | As mesmas |
| Cena com doze entradas e a campanha seguinte | Arquivos de 12.724, 13.940, 18.948 e 10.952 bytes | Os mesmos tamanhos |
| Mês de dois lares | 32 variantes dirigidas e 16 meses espontâneos | Os mesmos |

A coincidência por família é exata em cada linha do CSV, inclusive na quantidade de recusas. Os valores de saída são conferidos um a um contra as [referências históricas](<../../eval/native/>), como na placa. A rodada física não guardou o resumo dos arquivos de cena, por isso ali só dá para comparar tamanhos.

A cena passou pela retomada que falhou em 23/12. Isso **não** esclarece aquela falha. Ela veio do prazo do supervisor, que não participa deste ensaio.

## Falhas plantadas

Concordar com a placa só vale se o ensaio também reprovar um kernel errado. Trocamos uma instrução do PTX por vez e repetimos as referências da família. São quatro trocas em cada uma de 39 famílias, em pontos sorteados com semente fixa. As nove famílias mais lentas ficaram fora.

| Troca em uma instrução | Plantadas | Percebidas |
| --- | ---: | ---: |
| Soma por subtração, ou o inverso | 39 | 26 |
| Comparação pela vizinha, como `<` por `≤` | 39 | 25 |
| Máximo por mínimo, ou o inverso | 39 | 22 |
| Constante acrescida de um | 39 | 13 |
| **Total** | **156** | **86** |

As 70 restantes não mudaram nenhuma resposta conferida. Algumas não têm efeito, como subtrair zero em vez de somar. Outras ficam em caminhos sem caso de referência. Em `appraisal`, por exemplo, nenhum caso distingue o limite 10.000 de 10.001. A rodada na placa usa os mesmos casos, então a taxa mede principalmente as referências. Ela mostra onde faltam vetores, em qualquer das duas máquinas.

Sete trocas esgotaram o prazo na primeira passada, com o Mac ocupado. Repetidas com prazo largo, todas terminaram sem erro e contam como não percebidas.

## Ordem das threads

O simulador pode mudar a ordem em que as threads avançam. Repetimos a vila, as sete ações da cena e as famílias `direction` e `march` em duas ordens aleatórias e duas adversariais. A família `space`, a terceira e última com operações atômicas, passou em uma de cada tipo. Foram 42 execuções sem falha. Os quatro arquivos da cena saíram idênticos nas cinco ordens, contando a determinística.

## Como foi montado

- **PTX.** O Mac construiu os 49 módulos e os bytes saíram iguais aos revisados. O Cargo mistura o sistema de origem no identificador de cada pacote. O roteiro repassa os identificadores do Linux, e a diferença some.
- **Simulador.** [PantheonSim](https://github.com/pantheongpu/pantheonsim) 0.2.3, licença Apache-2.0, no lugar de `libcuda.so.1`. Ele interpreta o PTX e se apresenta como uma RTX 4080 com 8.188 MiB. Roda em contêiner x86-64 sem rede, com o repositório montado somente para leitura.
- **Arnês.** Um executável de ensaio ocupa o lugar do supervisor. O pedido, o código do driver e a conferência da resposta são os do produto. Mudam quatro pontos: não há supervisor nem processo isolado, o prazo de 100 ms por lote passa a dez minutos, o nome esperado da placa é o do simulador e a opção de cache é ignorada.

## Tempo no Mac

As 144 execuções das 48 famílias somaram 47 minutos de processo. As mais demoradas foram `play`, com dez minutos, e `utility`, com quatro. Um lote de 64 vilas por um ano levou 0,82 s, contra 3,17 ms na placa. O simulador é cerca de 260 vezes mais lento nesse kernel. Ele serve para casos pequenos de regra. Um mundo de 50 anos no tamanho dos perfis de aceite fica fora do alcance.

## O que o ensaio não mostra

- Tempo, energia, temperatura e VRAM. O simulador cobra o tamanho exato de cada reserva. O driver arredonda e ainda ocupa memória com contexto e código.
- A compilação que o driver faz do PTX para a placa. Um defeito introduzido ali só aparece na RTX.
- Corridas que dependem do hardware. As ordens simuladas são uma amostra, e só três módulos usam operações atômicas.
- O supervisor `hc-guard`, com admissão, prazo, cancelamento e isolamento.
- Kernels futuros. A coincidência vale para estes 49 módulos e estes casos.

## Reproduzir

O [anexo](<2026-12-26-mac-simulator.txt>) traz a revisão, os resumos do simulador, a alteração completa do código de ensaio e as saídas. Os comandos abaixo pressupõem o contêiner montado e os exemplos construídos a partir dessa cópia.

```bash
export LD_LIBRARY_PATH="$simulador" VGPU_GPU=nvidia/rtx4080 VGPU_VRAM_MB=8188 VGPU_SASS=0
"$bin/examples/check_rules" "$bin/hc-sim" "$modules" all
"$bin/examples/check_rules" "$bin/hc-sim" "$modules" all boundaries
"$bin/examples/check_rules" "$bin/hc-sim" "$modules" all missing
"$bin/examples/check_history" "$bin/hc-sim" "$modules"
"$bin/examples/check_exposure" "$bin/hc-sim" "$modules"
"$bin/examples/check_village" "$bin/hc-sim" "$modules"
scene=$(mktemp -d); month=$(mktemp -d)
for action in write read resume fork observe campaign reunion; do
  "$bin/examples/check_scene" "$bin/hc-sim" "$modules" "$action" "$scene" || break
done
"$bin/examples/check_month" "$bin/hc-sim" "$modules" write "$month"
"$bin/examples/check_month" "$bin/hc-sim" "$modules" verify "$month"
```

Para trocar a ordem das threads, definir `VGPU_SCHEDULER` como `random` ou `adversarial` e `VGPU_SCHEDULER_SEED` como 1 ou 2. O anexo lista a linha e a troca de cada falha plantada.
