# Vila definida pelo criador

A [ficha UNI-01](<society-dag.md#uni-01>) estende a [importação do mapa](<world-map.md>) e a [ocupação](<native-occupation.md>). O [ADR 0101](<../architecture/adr/0101-authored-worlds.md>) reserva o preenchimento das lacunas ao gerador interno.

## Plano de teste anterior à implementação

1. **T1** · Importar lugares fora de ordem, inclusive o zero e uma coordenada negativa. Conferir a escala, as casas, o mercado, a oficina e um lote permitido. Comparar as duas direções da estrada por ID, local e tempo, incluindo uma duração maior que 32 bits. O lote permanece desocupado e fora dos prédios existentes.
2. **T2** · Pedir 100 pessoas e fornecer duas com casas, saldos, vínculo, bem e posto. Conservar a ordem e os valores, inclusive uma casa fechada a novas atribuições. Na GPU, preencher somente as vagas e lotes autorizados. Reconciliar os 98 novos moradores, as vagas, os postos e os recursos antes de publicar.
3. **T3** · Duplicar IDs por tabela, disputar o mesmo bem, retirar uma capacidade ou referência e tentar morar no mercado. Conferir qual restrição e qual ID falharam. Distinguir capacidade declarada zero de capacidade desconhecida. Na GPU, diferenciar 99 camas para 100 pessoas de uma crise alimentar solicitada com camas suficientes e apenas 60 porções. Recusar o cenário impossível sem ocupação parcial.
4. **Privacidade** · Formatar a vila e os dados iniciais para depuração. Conferir que a saída omite os moradores, os vínculos, as posses, os postos e os saldos.

## Contrato disponível no host

O coordenador chama [`AuthoredVillage::import`](<../../crates/engine/src/world_map/authored.rs>) com `Layout`, `Initial` e `Scenario`. A vila mantém as fatias originais por empréstimo, inclusive os dados privados. A formatação de depuração de `Initial` e `AuthoredVillage` omite as tabelas. A posição usa dois inteiros com sinal e uma escala positiva em centímetros por unidade. A duração de cada trecho continua expressa em segundos inteiros e independe da escala.

| Entrada | Interpretação |
| --- | --- |
| `Premise` | Edifício existente. A capacidade em pessoas é obrigatória. Só `Home` aceita residência. O campo `fill` autoriza o preenchimento de camas restantes. |
| `Plot` | Lote em local existente onde o criador permite uma nova casa, com limite explícito de camas. |
| `Founder` | Pessoa fixa com a conta de [produção](<../../crates/engine/src/production.rs>) em unidades inteiras e uma casa existente. |
| `Bond` | Vínculo dirigido entre duas pessoas existentes. |
| `Asset` | Lote identificado de unidades inteiras de um recurso. Tem um único proprietário. |
| `Post` | Cargo num prédio existente. O titular é fixo ou o criador declara a vaga aberta. |

Cada tabela tem IDs próprios. Os tipos de vínculo e recurso e o papel de um posto são identificadores do catálogo do autor. O importador preserva esses valores. A interpretação dos catálogos e os efeitos de uma ocupação ficam para as etapas da simulação.

A visão `map()` mantém os tempos e a ordem das rotas. Apenas os lugares e prédios existentes são projetados nos tipos de MAP-01. Uma chamada a `LocalGpu::occupy` com essa visão resulta em `RouteError::Transport(Error::Shape)` antes da submissão. Esse método de MAP-03 trata os prédios como casas e desconhece os moradores fixos. Para gerar a vila, o coordenador precisa conservar a entrada completa.

## Verificação da importação

A primeira compilação do [teste público](<../../crates/engine/tests/authored_village.rs>) falhou pela ausência do módulo `authored`. O [teste de regressão](<../../crates/engine/src/world_map/occupation_tests.rs>) reproduziu a aceitação indevida do mapa pelo alocador antigo. No primeiro ensaio, o caso de residência no mercado também omitia uma pessoa referenciada. A correção manteve as duas pessoas e isolou a mudança do prédio. Para repetir os controles, use um [alvo descartável](<version-evidence.md#descarte-automático>) e execute `cargo test --frozen -p hermeneutic-core --test authored_village` e `cargo test --frozen -p hermeneutic-core --lib world_map`.

## Plano de ocupação na GPU

Antes de implementar o programa 17 de HCS1, fixar a vila com os moradores 90 e 0 na casa fechada 7, com saldos 35 e 4. O mercado fica no local 0. Uma segunda casa oferece 70 camas e o lote 7 autoriza 28. O mesmo ID nas tabelas de casa e lote deve permanecer distinto. Um posto pertence a 90 e o segundo está aberto. O equipamento 9 pertence a 90. A pessoa 0 mantém um vínculo com 90. Repetir as provas com 64, 128 e 256 threads.

1. **T1** · Conferir a identidade do mapa, dos lotes e dos registros privados antes e depois de cada solicitação. A ocupação é uma saída separada.
2. **T2** · Com 60 porções e crise solicitada, conferir 100 moradores únicos, 40 porções em falta, nenhum salário novo, o primeiro posto preservado e o segundo atribuído ao primeiro morador gerado. Com 110 porções e cenário normal, conferir sobra 10. Inverter as tabelas de casas e manter as atribuições por ID.
3. **T3** · Reduzir uma cama do lote, retirar o caminho de volta, solicitar ou omitir a crise indevidamente, exceder as vagas da casa fixa e preencher o limite de população. Conferir o diagnóstico sem ocupação parcial. A entrada malformada ao lado de uma válida não pode alterar sua vizinha.

## Ocupação e diagnósticos

Após a importação, o coordenador chama [`populate`](<../../crates/engine/src/world_map/authored/settlement.rs>) com a GPU local, o estoque e a largura de execução. O [programa 17](<../../kernels/src/society/authored.rs>) recebe a conectividade dirigida e os endereços residenciais. Os tempos de viagem, as coordenadas, as relações e as posses continuam disponíveis na entrada original. A alimentação usa porções individuais em um único local. A alocação inicial reserva uma porção por pessoa enquanto durar o estoque. O consumo ocorre em ato posterior.

O dispositivo reserva as vagas dos moradores fornecidos na ordem da entrada. Atribui os menores IDs livres a partir de zero aos novos moradores, com saldo zero. Entre as vagas com acesso de ida e volta, preenche primeiro as casas abertas e depois os lotes, por ID crescente dentro de cada grupo. O lote ocupado representa a permissão usada para criar a casa. O mapa original permanece inalterado. Cada cargo aberto recebe o próximo morador gerado disponível, na ordem de entrada dos cargos. O resultado continua privado com o coordenador.

A GPU verifica, na ordem, excesso de moradores fixos, falta de vagas, acesso insuficiente e compatibilidade da escassez com o pedido. Um diagnóstico negativo conserva todas as porções e não publica moradores. O leitor confere o tamanho, as identidades, as contas, a autorização das casas, a lotação, os titulares e o balanço das porções antes de entregar o resultado.

A execução admite de 1 a 128 moradores, até 16 locais, 32 estradas dirigidas, 32 casas e lotes somados e 32 cargos. O limite da importação pode exceder o da ocupação. A cobertura é local no perfil Metal. A vaga de cargo representa a titularidade inicial. O contrato de trabalho, a viagem ao posto e o serviço exigem atos próprios.

## Como repetir

O teste do programa começou com a ausência de `authored` no conjunto revisado e o do plano falhou com plano desconhecido. O primeiro teste Rust no M1 também detectou arquivos de referência ausentes na cópia de trabalho. A cópia completa sobre `dc93c199` com os mesmos testes isolou os 18 erros de compilação pela ausência dos tipos e métodos de ocupação. Os testes de host usam respostas fixas. Para repeti-los, rode `cargo test --frozen -p hermeneutic-core --lib world_map::authored` em alvo descartável. O [consumidor](<../../crates/engine/examples/check_authored.rs>) e o [plano de prova](<../../scripts/metal/plans/authored.py>) exigem uma revisão limpa, o M1 supervisionado e os [controles cumulativos](<gpu-qualification.md#controles-cumulativos>).
