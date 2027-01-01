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

## Verificação e próximos passos

A primeira compilação do [teste público](<../../crates/engine/tests/authored_village.rs>) falhou pela ausência do módulo `authored`. O [teste de regressão](<../../crates/engine/src/world_map/occupation_tests.rs>) reproduziu a aceitação indevida do mapa pelo alocador antigo. No primeiro ensaio, o caso de residência no mercado também omitia uma pessoa referenciada. A correção manteve as duas pessoas e isolou a mudança do prédio. Para repetir os controles, use um [alvo descartável](<version-evidence.md#descarte-automático>) e execute `cargo test --frozen -p hermeneutic-core --test authored_village` e `cargo test --frozen -p hermeneutic-core --lib world_map`.

UNI-01 continua em curso. A verificação estrutural não avalia a viabilidade da lotação. Ainda faltam a reserva dos ocupantes fixos na GPU, o preenchimento autorizado, a conciliação e as provas físicas com as três larguras e os controles de segurança do perfil.
