# Escuta por vizinhança na GPU

[Critérios de FUT-03](<society-dag.md#fut-03>) · [Mapa importado](<world-map.md>) · [Fala confirmada](<native-encounter.md>)

## Plano anterior à implementação

1. **T1** · Comparar as percepções por ID entre a busca indexada e a enumeração exaustiva da GPU. Usar coordenadas nas duas pontas de uma célula, coordenadas extremas, locais unidos por uma rota e pessoas distantes. Comparar a soma das vizinhanças com todos os pares. Exercitar também uma praça cheia.
2. **T2** · Manter um único ato, seu elenco e nove testemunhas em páginas separadas. Conferir o destinatário, a barreira fechada, a distância, a atenção e o sussurro. Apenas a escuta direta permite acesso ao conteúdo. As demais vistas ficam restritas a fragmento ou ausência.
3. **T3** · Reordenar presenças e alterar o tamanho das páginas sem jogador. Comparar cada perspectiva e recibo de sorteio com a execução anterior nas larguras 64, 128 e 256.
4. No host, usar apenas quadros congelados. Recusar tamanhos e referências incompatíveis, identidades repetidas, páginas incompletas, canais inválidos e retornos sem vínculo com a fala. Verificar a omissão dos dados privados em diagnósticos.

## O que a consulta devolve

A chamada [`LocalGpu::listeners`](<../../crates/engine/src/listeners.rs>) recebe um ato de fala já resolvido, a tabela de IDs globais do elenco e uma fotografia das presenças no instante daquele ato. Use a ordem original dos participantes. Em `Speech`, o autor ocupa uma posição do elenco e os bits de `targets` indicam os destinatários explícitos. `None` representa uma fala para o grupo e `Some(0)` uma fala sem alvo explícito. Nenhum bit é destinado às testemunhas externas.

O responsável pelo mundo guarda um único `Audience`. A consulta preserva o ato recebido e não produz novo turno, consumo, memória ou mudança de confiança. Para repetir uma leitura, guarde também o mapa, a fotografia, a chave da cena e os IDs do elenco. Quem fornece os dados precisa manter a mesma revisão do mundo para todas essas entradas.

- `speech()` entrega o original ao apresentador autorizado. `person(slot)` permite consultar a tabela da cena. `target(id)` distingue o destinatário explícito de quem apenas escutou.
- `witness(id)` entrega somente o canal acústico daquela pessoa. Uma escuta direta contém fato e instante locais. O tom fica pendente de interpretação. Um fragmento só identifica a ocorrência e o instante. `Absent` não revela o fato. Um ID ausente da fotografia recebe `None`.
- `draw(id)` e `statistics()` são diagnósticos privados do responsável pelo mundo. O texto de depuração de `Audience` oculta todo o conteúdo. Nenhum observador recebe a lista de ouvintes.

## Fotografia e índice

Cada presença informa uma posição em metros inteiros no eixo local usado em [FAL-02](<native-encounter.md>). Uma barreira também exige local e posição. A entrada contém somente os IDs de lugares do mapa, o elenco, as presenças e as barreiras vigentes. Uma rota, mesmo com duração de um segundo, nunca transmite som entre dois lugares.

O [kernel Rust](<../../kernels/src/society/listeners.rs>) reconstrói o índice em cada chamada. Primeiro ordena referências por pessoa e recusa duplicatas. No modo `Indexed`, uma segunda ordenação por local, célula de oito metros e ID reúne cada grupo. A soma dos tamanhos dos grupos anteriores dá o início do intervalo contíguo de cada célula ocupada. Duas buscas binárias delimitam o intervalo do falante, com raio igual ao dobro do alcance aberto. Usar as células inteiras inclui os extremos e pode trazer candidatos extras. Um ID ocupa um único intervalo.

O modo `Exhaustive` percorre a lista inteira por ID, incluindo os outros lugares, sem consultar células. A avaliação final de cada par é a mesma nos dois modos. A GPU devolve quantos candidatos examinou para a fala e quantos tiveram escuta direta ou fragmentária. Calcula também a soma dos tamanhos das vizinhanças para todas as origens possíveis com aquele volume e ruído, sempre retirando o próprio falante. Essas contagens medem pares candidatos. O custo de reconstruir o índice e escrever um registro por pessoa continua presente. Se todos ocupam a mesma célula, a soma pode atingir `N × (N − 1)`.

## Alcance e atenção

A [regra de escuta](<../architecture/simulation-model.md#82-quem-ouve>) usa a distância absoluta neste eixo. Somente obstáculos estritamente entre as pontas afetam o par. Uma porta aberta é representada pela ausência da barreira.

| Volume | Alcance em metros | Obstáculos |
| --- | --- | --- |
| Sussurro | 1 | Parede ou porta fechada bloqueia. |
| Normal | `8 − piso(ruído / 2000)` | Parede ou porta fechada bloqueia. Uma ou mais janelas reduzem o alcance à metade uma única vez, arredondando para baixo. |
| Grito | 30 | Atravessa portas. Uma ou mais paredes reduzem o alcance a 15. |

O destinatário explícito, os participantes de uma fala ao grupo e quem ouve um grito têm atenção suficiente no alcance direto. Para uma fala normal, outra pessoa próxima pode estar atenta conforme a fotografia. Para um sussurro dirigido a outra pessoa, a testemunha só pode obter fragmento. Sem atenção suficiente, ou entre o alcance direto e o dobro dele, a chance de fragmento é 5.000 pontos-base para sussurro e 3.000 nos demais volumes. Uma barreira bloqueante, distância excessiva ou local diferente impede até o sorteio.

O sorteio usa Philox com a chave de cena de 64 bits e contador inicial `[0x0505, pessoa, fato, instante]`. O primeiro campo reserva os códigos de percepção e fragmento. O quarto byte desse campo guarda a tentativa, começando em zero. O [sorteador](<../../kernels/src/draws.rs>) rejeita a sobra superior na divisão por 10.000 e admite até 64 tentativas. O recibo conserva a palavra aceita e a quantidade de tentativas, mesmo quando o fragmento falha. Conserve uma chave distinta por cena e uma identidade de fato única na cena. Ordem das presenças, largura de execução e página não entram no contador.

## Formato e limites

O programa 3 de [HCS1](<../architecture/adr/0100-society-pages.md>) usa uma linha por fala. A fotografia admite até 256 lugares, 100 pessoas incluindo o elenco e 128 obstáculos. O elenco tem de uma a oito pessoas. Cada página lógica de testemunhas recebe de uma a 32 pessoas, com a última possivelmente menor. O programa recusa capacidade excedida, local desconhecido, pessoa repetida, participante ausente, autor ou destinatário inválido, ruído fora de 0 a 10.000 e paginação inválida. Uma recusa ou uma resposta corrompida invalida a linha inteira.

| Parte | Palavras `u32` em ordem |
| --- | --- |
| Entrada | Fato, instante, posição do autor no elenco, máscara ou `u32::MAX` para grupo, volume, ruído, chave baixa e alta, busca (0 índice, 1 exaustiva), tamanho de página, quantidades de lugares, participantes, pessoas e obstáculos |
| Tabelas de entrada | IDs dos lugares, IDs do elenco, presenças (ID, local, posição, atenção 0 ou 1) e obstáculos (local, posição, tipo 3 porta fechada, 4 janela ou 6 parede) |
| Saída | Fato, instante, ID global do autor, pessoas, elenco, páginas, células, examinados, confirmados, soma das vizinhanças, pares possíveis, busca |
| Índice | Posições das presenças na ordem da busca. Para cada célula ocupada, local, célula, início e quantidade. O modo exaustivo dispensa as células. |
| Percepções | Um registro por posição do elenco. Depois, para cada página, a quantidade e os registros de testemunhas em ordem de busca. Cada registro contém ID, papel (0 testemunha, 1 participante, 2 destinatário, 3 autor), canal (0 ausência, 1 direto, 2 fragmento), tentativas e palavra aceita. Sem sorteio os dois últimos campos valem zero. |

O adaptador valida o vínculo com a fala, referências, limites, prefixos, papéis, ordem de testemunhas e recibos antes de entregar o resultado. O teste de troca de IDs verifica que um fragmento não pode ser entregue ao vizinho por inversão de linhas. A filtragem acústica e os sorteios acontecem apenas na GPU.

## Como conferir

Os testes de formato rodam com `cargo test --frozen -p hermeneutic-core --lib listeners::tests`. No M1, use o [consumidor físico](<../../crates/engine/examples/check_listeners.rs>) e o [plano de medição](<../../scripts/metal/plans/listeners.py>) em uma revisão técnica limpa. Execute `bash scripts/metal/qualify.sh listeners DIRETORIO_NOVO SHA_BASE` com um destino externo à árvore. Após a conclusão, confira os registros com `python3 -B scripts/metal/record.py listeners DIRETORIO_NOVO`. A qualificação vale somente para o perfil ensaiado.

## Regressão de publicação

No primeiro caso esparso, comparar o recibo completo da pessoa 99 nas larguras 64, 128 e 256, com a validação de shaders ligada e desligada. Fixar o vetor publicado pelo modo comum e preservar a rejeição de um canal fora do domínio. O canal, a contagem de tentativas e a palavra sorteada são campos independentes no quadro.

O kernel registra provisoriamente os candidatos a fragmentos. Uma segunda passagem da mesma thread percorre o elenco e as páginas de testemunhas, consome o endereço Philox de cada candidato e confirma a contagem. Uma recusa apaga a projeção inteira antes de publicar o selo.

Em cada posição candidata a busca de barreiras acumula a maior perda de alcance na linha de escuta. O percurso completo conserva o bloqueio mesmo com outras barreiras no segmento. A regressão da porta fechada verifica que as seis pessoas atrás da porta continuam sem percepção e sem sorteio.
