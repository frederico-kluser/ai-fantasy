# Oportunidades de fala na ponte · 17/12/2026

O [executor remoto](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50184084347>)
rodou 400 pares, incluindo 50 pares de S04, na revisão `cc471e5` de GRP-01.
Os registros passaram por replay com zero inferências. As sementes e os passos
estão no [artefato da execução](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50184084347/artifacts/17175757647>).
A [decisão arquitetural](<../architecture/adr/0025-speaking-opportunities.md>)
descreve a pontuação vista por cada personagem.

| Medida de Cid em S04 | A | B |
| --- | ---: | ---: |
| Decisões com Cid presente | 2.000 | 2.000 |
| Elegível para concorrer ao turno | 732 | 862 |
| Selecionado | 167 | 214 |
| Atos realizados | 167 | 214 |
| Abertura pública com incremento | 201 | 189 |
| Familiaridade com o tópico | 364 | 508 |
| Risco percebido com redução | 1.888 | 1.889 |
| Ajuste de hierarquia conhecido | 0 | 0 |

Na [referência OBS-02](<2026-12-17-social-baseline.md>), Cid foi escolhido 308 vezes
e perdeu 956 sorteios entre os 4.000 pontos observados. Na revisão GRP-01, passou
a 381 escolhas e 1.213 perdas. A diferença observada inclui os desdobramentos
das decisões anteriores. A configuração de S04 varia a posição inicial e a
exposição espacial. A coorte registrou zero ajustes de hierarquia para Cid.
O teste controlado varia a presença de um superior reconhecido e verifica a
abertura e a inibição em termos separados.

A mesma interrupção tem dois efeitos no teste de aviso. Um ouvinte que já
reconhece a pessoa mencionada como ameaça conserva o efeito de reconhecimento.
Outro ouvinte sente também raiva. Um fragmento de fala segue sem atribuição
do conteúdo oculto. A obrigação e os limites de silêncio continuam testados
pelas regras independentes do turno.

A comparação descreve a revisão isolada de GRP-01. Ela permitirá verificar mais
tarde a composição com reparação, corpo e atenção aos subgrupos.
