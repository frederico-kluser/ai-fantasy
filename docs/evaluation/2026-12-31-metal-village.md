# Um ano de vila no Apple M1

[Reprodução e regras](<../engineering/native-metal-village.md>) · [Referências de estado](<../../eval/native/village.txt>) · [Receitas com cotas](<../../eval/native/village-quotas.txt>) · [Saídas](<2026-12-31-metal-village.txt>)

## O que a simulação mostra

Partindo da semente `[773300, 7703]` e de 300 pessoas, o motor fundou 75 lares. No regime de crise, um lar começou com 82 moedas próprias, recebeu quatro emprestadas e chegou ao fim do dia 120 com 85 moedas e dívida de quatro. No fechamento seguinte, o lar 0 tinha 81 moedas e a dívida estava quitada. Todos os cinco empréstimos foram pagos.

A crise ocorre por regra no dia 121. O calendário programa duas mortes e reúne 60 pessoas. A identidade de quem se encontra depende da escolha ponderada e da disputa por atenção. Nessa execução o morador 2 procurou o 7 e conseguiu o encontro. Ao todo, a GPU confirmou 24 encontros e seis refeições no dia. O morador 43 pagou duas moedas do lar 40 ao lar 41 por uma refeição. A primeira rotação do ano usou a palavra 1.228.471.049. Trocar apenas a palavra baixa da semente para 773301 mudou esse sorteio para 3.174.748.338.

### Efeito do regime

As quatro execuções abaixo preservam população inicial, duração e semente. Alterar o regime em uma receita muda várias regras em conjunto. As contagens de refeições se referem às compras públicas simuladas. O perfil tranquilo desliga essa atividade e as reuniões.

| Regime | Vivos no fim | Turnos | Trabalho | Encontros | Refeições | Eventos |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Tranquilo | 300 | 109.500 | 29.400 | 0 | 0 | 112.056 |
| Rotina | 300 | 109.500 | 29.400 | 156 | 121 | 112.749 |
| Feira | 300 | 109.500 | 29.400 | 418 | 181 | 113.775 |
| Crise | 298 | 109.010 | 29.400 | 185 | 127 | 112.362 |

## Reprodução e limites

O [observador](<../../crates/engine/examples/village.rs>) gravou a fundação, avançou até os dias 120 e 121 e consultou pessoa, lar e diário antes de fechar o ano. O [teste local](<../../crates/engine/examples/check_local_village.rs>) usou outro corte, no dia 181. Os dois caminhos resultaram nos mesmos 262.016 bytes da execução direta. O SHA-256 do arquivo HCV1 foi `2d953018e70402eed6c44240a5085868551f3f98cf76ae0eaa3d2b7136879c6b`. A projeção histórica usa outro conjunto de campos e teve SHA-256 `66b24a4f15ff1d8e0dba3608c3e63d71f6edc1138ac2a57aac38ae042c075858`.

- Para 16 receitas e larguras de 64, 128 e 256 threads, comparar as 96 projeções dos dias 181 e 365 com os valores congelados. Inverter a ordem do lote anual. Conferir também cada uma das 48 continuações contra o arquivo anual produzido diretamente.
- Reabrir um arquivo alterado no byte 1.024, solicitar um lote misto com 301 fundadores em uma linha e testar a ausência de executor. Os três pedidos devem falhar por razões distintas.
- Com as cotas de fundação, conferir os dois resumos de cada uma das 64 receitas aceitas, comparar 46 continuações e exigir a recusa das 12 inválidas.

O primeiro ensaio encontrou igualdade nas trajetórias, mas a interface ainda agrupava as recusas com erros de integridade. A segunda versão separou os dois resultados e adicionou controles de guarda, de linha posterior danificada e de bytes excedentes. A [ponte](<../../kernels/metal/README.md#vila-e-continuação>) também passou a conferir a posição da barreira final e a rejeitar uma barreira estranha ao código revisado.

Estes ensaios verificam o contrato fechado do piloto anual. A comparação com o acervo cobre os campos da projeção e o controle de continuidade compara todos os bytes do HCV1. A execução do piloto usa Rust e Metal sem modelo de linguagem. O M1 não executou o experimento mensal de dois lares nem as cenas sociais nesta avaliação. Permanecem sem aceite a integração de décadas, a escala regional e os critérios formais de população e vida do [roteiro](<../../ROADMAP.md#dag>).

## Registro das tentativas

O primeiro ensaio usou o adaptador de erros genérico. Na primeira execução após separar recusas, a fundação foi salva, mas o avanço ao dia 120 terminou com `Dispatch`. O supervisor não entregou estado parcial. A leitura externa de memória livre passou de 66% na admissão para 65% depois da falha. O registro disponível não identifica a causa com certeza. O adaptador passou a oferecer rastreamento das autorizações do pai para distinguir interrupção, falha da placa e recusa da entrada. O arquivo da fundação foi reaberto e produziu o mesmo dia 120 da coleta final.

A coleta final ocorreu em 31/12/2026 das 13h50min30s às 13h50min36s UTC no Apple M1 com 16 GiB, macOS 27.2, Metal 32023.921 e Rust 1.100.1. Executar a receita com `export HC_METAL_VILLAGE_TRACE=1`. O [anexo](<2026-12-31-metal-village.txt>) inclui o manifesto, as identidades dos executáveis e as saídas de todos os cenários. Os dois comandos de comparação `cmp` retornaram zero. O atalho e os diagnósticos de regressão do Metal passaram separadamente.

Nas 240 autorizações de 48 operações do observador, da demonstração e das cotas, a maior soma de RSS dos dois processos foi 111.722.496 bytes. A estimativa mínima de memória disponível após a reserva foi 11.070.278.205 bytes. Essas são amostras nas autorizações. A ausência intencional do executor falhou antes do primeiro despacho. A GPU recusou o lote misto e as 12 receitas de cotas inválidas. Cada pedido recusado terminou com uma resposta própria e sem expor as demais linhas.

Os horários incluem preparação, leitura e verificação pelo host. O alcance é funcional e não estabelece uma marca de desempenho. Em divergência, preservar o arquivo de origem e repetir a partir da última revisão íntegra, com as mesmas entradas e sem aceitar resultados parciais.
