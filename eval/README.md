# Cenas douradas

Vinte roteiros fictícios em cinco cenários para a [avaliação do produto](<../docs/engineering/evaluation.md>).
Cada configuração guarda o elenco, o lugar, os laços, a história, a premissa, as duas seeds e as
entradas do roteiro. Os passos automáticos usam as escolhas do motor com a seed da cena.

As referências históricas ficam fora das cenas: o catálogo está em
[fontes históricas](<../docs/engineering/historical-sources.md>) e os ponteiros e exemplos
sintéticos, em [eval/history](<history/README.md>). Nenhum dado real de fonte histórica é
versionado no repositório.

## Executar com IA falsa

Com Node 24 e `npm ci`, execute `npm run eval:fake`. O executor valida os arquivos, usa as APIs
de sessão do motor e compara cada execução com `golden/*.golden.jsonl`. As falas livres usam o ato
validado do roteiro como resposta falsa do SOM. O modelo de texto falso encena os atos mantendo
o registro da fala separado das decisões do motor. O mesmo teste roda no CI, sem rede ou chave.

O ouro guarda as versões e os hashes de cada abertura, os passos, os sorteios e os eventos do
motor. Depois de uma mudança intencional nas regras, regrave com `npm run eval:fake -- --update`
e revise as diferenças. A regra de versionamento do motor está na
[estratégia de testes](<../docs/engineering/testing-strategy.md#6-ouro-transcrições-simbólicas>).

## Gravar com IA real

Configure `OPENROUTER_API_KEY` no ambiente ou no `.env` da raiz. Execute
`npm run eval:live -- 05-tres-dias-fora` para gravar o reencontro. Passe todos os ids desejados
para gravar um conjunto, ou execute `npm run eval:live` para percorrer os vinte roteiros em ordem.

O comando inicia um servidor em `127.0.0.1` numa porta própria com `AI_MODE=openrouter` e grava
cada cena em `data/campaigns/`, com um JSONL por fatia. As gravações aparecem em **Sessões**
ao abrir o site com `npm start`. O registro conserva a leitura do SOM e distingue as aplicações
diretas, confirmadas, corrigidas e de menu. A leitura segue quando preserva o ato do roteiro e
passa pela validação do motor, mesmo que a intensidade seja diferente. As encenações guardam a
fala, o gesto, a latência e as tentativas cobradas.

A rodada com avaliação humana segue a [rubrica](<../docs/engineering/evaluation.md#3-rubrica-por-fala>).

## Roteiros

| Cenário | Cena | Mecânica observável |
| --- | --- | --- |
| Taverna | [01 · Convite no balcão](<scenes/01-convite-no-balcao.json>) | Toque sedutor altera atração e desejo antes do convite. |
| Taverna | [02 · Brinde atravessado](<scenes/02-brinde-atravessado.json>) | A provocação diverte o amigo e irrita a testemunha. |
| Taverna | [03 · A última moeda](<scenes/03-ultima-moeda.json>) | O credor cita a dívida real, pede as moedas e recebe uma resposta. |
| Taverna | [04 · Mesa sem jogador](<scenes/04-mesa-sem-jogador.json>) | Três NPCs falam e respondem entre si. |
| Cozinha | [05 · Três dias fora](<scenes/05-tres-dias-fora.json>) | A distância aumenta a saudade e o segredo persiste no reencontro após 72 horas. |
| Cozinha | [06 · O mesmo teto](<scenes/06-mesmo-teto.json>) | O mesmo intervalo com os amigos juntos preserva a intimidade dirigida. |
| Cozinha | [07 · Carta em voz baixa](<scenes/07-carta-em-voz-baixa.json>) | O destinatário recebe o segredo e a vizinha ouve um fragmento do ato. |
| Cozinha | [08 · A promessa quebrada](<scenes/08-promessa-quebrada.json>) | A desculpa menciona a promessa e o irmão recusa. |
| Floresta | [09 · Sombra entre árvores](<scenes/09-sombra-entre-arvores.json>) | A associação com a floresta eleva a ameaça sentida por Bia. |
| Floresta | [10 · Meu pai está aqui](<scenes/10-meu-pai-esta-aqui.json>) | O pai ao lado reduz a ameaça e o déficit de segurança física. |
| Floresta | [11 · Clareira junto à água](<scenes/11-clareira-junto-a-agua.json>) | A água fornece o caso de controle para o medo associado à floresta. |
| Floresta | [12 · Escuta na trilha](<scenes/12-escuta-na-trilha.json>) | Uma pergunta sobre o lugar cria obrigação de resposta. |
| Escritório | [13 · Reunião mal resolvida](<scenes/13-reuniao-mal-resolvida.json>) | A acusação cita a humilhação que consta na história do elenco. |
| Escritório | [14 · Prazo trocado](<scenes/14-prazo-trocado.json>) | O pedido de informação recebe uma recusa. |
| Escritório | [15 · A mesma piada](<scenes/15-mesma-piada.json>) | O rival reage à provocação com raiva e vergonha. |
| Escritório | [16 · Posso ajudar?](<scenes/16-posso-ajudar.json>) | A oferta de ajuda recebe uma resposta parcial. |
| Nave | [17 · Saída da cabine](<scenes/17-saida-da-cabine.json>) | A necessidade de ir ao banheiro provoca a despedida na porta e encerra a fatia. |
| Nave | [18 · Turno sem pressa](<scenes/18-turno-sem-pressa.json>) | Os dois NPCs descansados ficam no mesmo intervalo de passos da cena anterior. |
| Nave | [19 · Turno de navegação](<scenes/19-turno-de-navegacao.json>) | A tripulação conversa a partir de laços profissionais e história compartilhada. |
| Nave | [20 · Mudar de cabine](<scenes/20-mudar-de-cabine.json>) | Iara caminha até ficar ao alcance de uma fala direta. |

## Referência legada

O manifesto [eval/legacy](<legacy/README.md>) congela os formatos, as versões, as sementes, os
oito fluxos e os recibos do leitor anterior da modalidade de conversa. Execute
`npm run eval:legacy` para repetir os casos sem rede e sem modelo. A especificação e o roteiro de
conferência estão em [referência legada](<../docs/engineering/legacy-reference.md>).

## Independência da narração

O manifesto [eval/independence](<independence/README.md>) pré-registra, para BASE-05, os casos,
as sementes, as versões, os controles e as métricas da independência entre simulação e
narração. Execute `npx vitest run --project scripts scripts/eval/independence.test.ts` para
repetir o adaptador que falha se consultado, o narrador falso alternado, o observador passivo e
a comparação de saída e volta. A especificação está em
[independência da narração](<../docs/engineering/independence-control.md>).
