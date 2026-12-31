# MAP-01 — Importar o mapa de um jogo

[Ficha do DAG v4](<society-dag.md#map-01>) · [Formação e vida social](<../architecture/adr/0097-living-society.md#formação-e-vida-social>)

## Plano de testes anterior à implementação

1. **T1** · Importar locais fora de ordem, uma construção e rotas com tempos inteiros distintos. Comparar as três fatias por identidade e conteúdo. Usar um tempo maior que o limite de 32 bits para detectar truncamento.
2. **T2** · Repetir um ID em cada tabela, retirar o local de uma construção, informar origem ou destino inexistente e pedir uma rota de duração zero. Verificar o erro tipado e os identificadores envolvidos em cada recusa.
3. **T3** · Solicitar uma crise para 100 pessoas em um mapa com uma única casa de capacidade dois. Conferir que a API mantém o pedido integral. A verificação de lotação pertence a MAP-03.

## Contrato de importação

A API [`WorldMap::import`](<../../crates/engine/src/world_map.rs>) recebe os locais, as construções, as rotas e o cenário. Uma chamada válida devolve uma visão imutável das três fatias originais pelo tempo do empréstimo. O cenário fica na visão por valor. O consumidor pode reutilizar os mesmos dados geográficos com outro cenário.

| Entrada | Unidade e significado |
| --- | --- |
| Locais | IDs `u32` estáveis. A posição na fatia não determina o ID. |
| `Building` | ID próprio, ID do local e capacidade de ocupação em pessoas. |
| `Route` | ID próprio, locais de partida e chegada e duração positiva em segundos inteiros `u64`. Cada sentido usa uma rota própria. |
| `Scenario` | População pedida em pessoas (`u32`) e indicador explícito de crise (`bool`). |

O zero é um ID válido. Cada tabela possui seu próprio conjunto de identificadores. Uma casa e seu local podem compartilhar o mesmo número. O host indexa apenas os IDs, sem alterar a ordem de origem. O tamanho dos índices temporários depende das contagens de registros, inclusive quando os IDs são esparsos.

## Recusas e limites

`ImportError` distingue o tipo e o ID repetido, identifica a construção ou rota e o local ausente, ou aponta a rota de duração zero. `Capacity` indica falha ao reservar os índices. Uma recusa deixa as entradas intactas e não entrega mapa parcial.

O contrato aceita locais desconectados e pedidos que excedem a capacidade declarada. Validar o formato preserva as condições que a GPU precisará avaliar. [MAP-02](<society-dag.md#map-02>) tratará conexões e caminhos e [MAP-03](<society-dag.md#map-03>) avaliará a ocupação e a prontidão do cenário. O contrato não ocupa construções nem executa deslocamentos.
