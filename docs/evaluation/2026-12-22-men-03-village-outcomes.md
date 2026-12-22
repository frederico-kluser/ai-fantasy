# MEN-03 — Uma vaga anunciada e dois futuros possíveis

## Cenário e previsão

Execução sobre a revisão `da75936`, em 2026-12-22, com Node 24 no
Mac mini. O pedido, o perfil e a projeção de MEN-03 usam a versão 1.
As dependências de vida, família, arquivo, alegações, impressões,
formação, reflexão e agenda também usam a versão 1. A abertura da
família fixa a chave 101 e 202 e a de reflexão usa 17 e 23. A
projeção não consome sorteios nem pede inferência de modelo.

O [contrato](<../engineering/village-outcomes.md>) registra a lista de
testes e os limites prévios. O [roteiro](<../../eval/village/outcomes/README.md>)
reconstrói as duas experiências sintéticas. No controle aritmético de
R08, uma aprendiz pode aceitar o emprego de três pontos, esperar por
zero ou perder dois em uma aula que abre uma encomenda de dez. O
controle de perspectiva troca somente a mensagem privada recebida pelo
morador 2 antes de ele transmitir a pista à aprendiz.

A pessoa 0 tem inteligência e importância de 10.000, estresse zero,
perspicácia de 8.000 e autoconfiança de 5.000. Com teto de 64 nós
cabem até seis alternativas, incluindo esperar, e três etapas. A
agenda oferece as tarefas 10 e 20, ambas com duração inicial de 120
segundos. A aula permite uma segunda etapa de 600 segundos. O prazo
dos projetos é 115.200. O horizonte comum de avaliação é de uma hora.

## Resultados da aprendiz

A enumeração independente atribui valores líquidos 8, 8, 8, −2 e −2
a cinco possibilidades de mesmo peso. O controle prevê a média 4.

| Entrada | Esperado | Observado |
| --- | --- | --- |
| Três apoios favoráveis em cinco | Aula melhor que emprego e espera | Valor 4 para a aula, 3 para o emprego e 0 para a espera. Massa 6.000 com valor 8 e massa 4.000 com valor −2. |
| Dois apoios favoráveis em cinco | Trabalho preferível | A aula passou a 2 e o emprego preservou 3. |
| Seis nós | Caber aula, encomenda e os dois resultados | A raiz, duas ações e três respostas usaram seis nós. Nenhum descarte em uma receita. |
| Cinco nós | Interromper sem aproveitar o retorno parcial | Houve um descarte em uma receita e perda de um ponto frente à enumeração. O trabalho de três continuou disponível. |
| Uma advertência unânime com perda de 5 já no início | Não contar ganhos posteriores | O ramo de 10.000 pontos-base terminou em recusa de valor −5. Os quatro nós usados cobriram a raiz, uma ação e duas respostas. |
| Certeza atribuída de 3.900 em cada uma de duas etapas | Conservar todas as respostas | Os três desfechos tiveram massas 6.100, 2.379 e 1.521, com valores 0, 2 e 12. O valor esperado inteiro foi 2. |
| Estresse de 8.000 ou importância de 2.000 | Reduzir busca sem remover oportunidades | Ambos produziram uma etapa, largura dois e limite de 16 nós. A aula incompleta foi descartada. O valor imediato e a espera permaneceram. |
| Seis receitas de três etapas com hipóteses aninhadas | Parar até o teto conjunto | Uma raiz, 13 ações, 26 consultas e 24 respostas ocuparam 64 nós. Quatro receitas completas, uma incompleta e uma fora da largura. |
| Ampliar o diagnóstico e inverter a ordem de receitas | Manter avaliação e custo | A única diferença foi a trilha de diagnóstico. A agenda, o arquivo e os estados corporais e de reflexão usados no teste conservaram os hashes. |

## Controle da oficina

A oficina é a questão pessoal 7. A versão 1 anuncia vaga aberta. No
segundo 86.400, a pessoa 1 envia essa versão a 0 e em privado informa
a 2 a versão 1 ou 2. A intervenção é o conteúdo desse segundo relato.
Aos 86.460, a pessoa 2 cita a pessoa 1 e transmite a versão recebida
ao morador 0. O arquivo completo já inclui essa entrega quando se lê
o primeiro corte.

| Leitura | Vaga mantida | Vaga desmentida |
| --- | --- | --- |
| Arquivo completo | `67c8a726a3b597f0` | `8974759bea80aa18` |
| Projeção em 86.400 | `7da3235d975d08fc` | `7da3235d975d08fc` |
| Projeção em 86.460 | `08e0bad42e9fb28c` | `68031c656e987007` |

O primeiro intervalo divergente entre os mundos foi (86.400, 86.460].
Houve uma contradição na tarefa 10, etapa 3, versão esperada 1 e
observada 2. A sequência foi interrompida por risco. Sem a entrega,
o resultado inicial foi idêntico até na reabertura sem o sufixo.
O fim das execuções foi o segundo corte pedido, em 86.460.

O comando reabriu os dois prefixos em JSON, reaplicou a entrega,
reabriu o diário e o pedido e reconstruiu a formação, a agenda e o
índice de alegações. As duas projeções se repetiram em cada mundo.
A primeira divergência de reprodução foi nula e a projeção final do
ramo desmentido se manteve em `68031c656e987007`.

## Reprodução e custo observado

```bash
npx vitest run --project engine src/village/outcomes.test.ts packages/engine/src/index.test.ts --project scripts scripts/eval/village-outcomes.test.ts src/village/goals.test.ts src/village/inference.test.ts src/village/claims.test.ts scripts/eval/village-inference.test.ts scripts/eval/village-goals.test.ts scripts/eval/village-material-goals.test.ts --maxWorkers=1
node scripts/eval/village-outcomes.ts
```

A ausência dos módulos e da exportação causou o primeiro vermelho. A
leitura mínima do valor imediato deixou 16 testes de comportamento
vermelhos. Na primeira implementação, o relato de quase um dia da
testemunha já tinha perdido a identificação na transmissão e a medição
de frequência não distinguia as fontes. O cenário controlado passou
a usar testemunhos recentes e reteve a perda de identificação como
controle. A duração inicial de uma receita repetida também precisou
coincidir com a duração da opção para exercitar o ciclo.

Na revisão, uma alegação de 86.420 apenas empatava com a original.
O erro foi registrado cedo demais. O novo teste exige que ele apareça
na revisão de 86.460, quando outro apoio torna a nova versão aceita.
Outro caso inicial aceitou uma evidência de 86.460 em leitura declarada
como 86.400. O controle corrigido recusa essa leitura inconsistente.

A execução focada passou em 108 testes de nove arquivos, incluindo
20 testes de projeção. Durou 15,97 s com pico de 464 MiB e um
trabalhador. Após a leitura inicial, o comando mediu 20 repetições
completas com média de 102,38 ms e p95 de 123,96 ms. O p95 corresponde
ao 19º tempo ordenado. O pico do processo foi 197 MiB. A medição inclui
preparação dos cenários, indexação, reabertura e conferência dos hashes.

## Limites e reversão

Os apoios são relatos sintéticos e as certezas de atribuição são
hipóteses de percepção. A medição não valida acerto de previsão em
população real, nem demonstra vantagem de uma busca geral na vila.
A ação efetiva depende de nova validação pelo coordenador. Em caso de
vazamento, preservar os dois arquivos, o diário e o primeiro instante
divergente. Retornar ao valor imediato e reverter a projeção conforme o
[ADR 0075](<../architecture/adr/0075-village-outcomes.md>).
