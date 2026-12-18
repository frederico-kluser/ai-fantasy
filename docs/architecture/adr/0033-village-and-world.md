# ADR 0033 — Coordenar a vida de uma vila e separar sua narração

- **Status** — Proposto. A direção de produto foi escolhida. A implementação ainda depende dos contratos e dos ensaios do roteiro.
- **Data** — 2026-12-18
- **Decisor da direção** — maintainer do AI Fantasy
- **Relacionado** — D-36 a D-38, ADRs 0013 a 0017, 0019, 0022 e 0028

## Contexto

O motor atual resolve uma fatia, espera a ação manual e aplica regras de continuidade entre encontros. A primeira entrega escolhida exige acompanhar 100 a 300 moradores por 50 anos, inclusive quando ninguém está conversando. O elenco de oito pessoas e o limite de lembranças da cena não são limites pretendidos para a história da vila.

Os resultados históricos e o custo medido constam do [caderno de decisões](<../../planning/village-vision.md>). O alvo da vila amplia o escopo definido pelo ADR 0013. Os formatos antigos precisam continuar identificáveis.

## Decisão proposta

1. Criar uma modalidade de campanha com calendário, identidades estáveis, locais funcionais e eventos concorrentes. Integrar o motor de encontros por projeção dos participantes. Preservar o modo de conversa e a leitura de seus arquivos conforme suas versões.
2. Separar fatos e causas persistentes, memórias individuais falíveis, hipóteses privadas e apresentação. O diagnóstico é passivo. O avanço e a reconstrução não podem ler classificações narrativas nem acionar provedores.
3. Congelar por campanha as regras, perfis, sementes e formatos. Adotar aritmética inteira, ordem explícita e gravação segmentada com pontos de restauração. Toda entrada externa passa por validação.
4. Permitir ao SOM classificar o que aconteceu, a pedido de um leitor. A LLM encena fatos e perspectivas autorizadas. Guardar a interpretação por período, ramo, fonte, versão e ponto de vista fora do estado histórico. Preservar o papel anterior do SOM somente na experiência histórica de conversa.
5. Avaliar reduções de escala de baixo para cima. Ao retornar, consolidar apenas intervalos cronologicamente válidos. Uma aproximação aprendida precisa de evidência independente e de decisão específica sobre dependências, licença, distribuição e determinismo. Este ADR não seleciona modelo, banco, linguagem nova ou infraestrutura de treino.

## Consequências

A história pode ser reproduzida sem narrador e os encontros existentes servem de controles. O custo passa a incluir agenda, índices, manutenção de direitos, arquivo durável e recomposição de intervalos. O risco principal é um agregado impossível de realizar ou muito caro para reconstruir. Antes de confirmar o retorno, a versão anterior continua legível.

O calendário, a API pública, os esquemas e os perfis recebem especificações próprias nas tarefas correspondentes. A aceitação desta proposta não autoriza migração destrutiva, execução paga ou distribuição de pesos.

## Alternativas consideradas

- Aumentar apenas o limite do elenco e percorrer todos os personagens a cada cinco segundos acoplaria as rotinas de décadas à frequência de uma reunião.
- Manter todas as cidades detalhadas durante toda a história oferece uma referência para amostras pequenas. Seu custo precisa entrar na comparação de escalas.
- Consultar um modelo de linguagem para resolver fatos ou atribuir intenção privada contraria a autoridade definida para a nova modalidade.

## Critérios de verificação

- Mesmas entradas, sementes e versões reproduzem estado, agenda e próximo sorteio após pausa e restauração.
- Ligar ou desligar narração, diagnóstico e exportação preserva a mesma trajetória.
- Transferências, sucessão, alternância de foco e migração mantêm identidades, direitos, balanços e fatos consolidados.
- Os experimentos separam plausibilidade, custo, integridade, naturalidade e casos sem evidência suficiente. O [ROADMAP](<../../../ROADMAP.md#marcos>) explicita os marcos.

## Reversão

Manter o leitor do formato anterior e a última campanha íntegra. Diante de uma divergência, impedir a promoção da combinação afetada e reproduzir o menor caso. Reverter código por PR e restaurar em cópia. O histórico aceito permanece preservado.
