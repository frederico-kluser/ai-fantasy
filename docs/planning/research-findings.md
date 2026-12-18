# Pesquisa incorporada ao planejamento do Hermeneutic Core

**18/12/2026 · Síntese para decisão.** [ROADMAP](<../../ROADMAP.md>) · [Relatório integral](<../studies/AI-Fantasy-Pesquisa.md>) · [Caderno de ensaios original](<../studies/AI-Fantasy-Ensaios.zip>) · [Concepção da vila](<village-vision.md>)

> A [revisão independente de 2026-12-18](<research-audit-2026-12-18.md>) está no fim deste
> documento. A síntese original foi preservada.

## O que já se pode decidir

A vila de 50 anos continua sendo o primeiro produto. Ela também será a referência para descobrir quais simplificações são defensáveis nas escalas superiores. O retorno a uma cidade precisa conservar os fatos que a ligam ao resto do mundo. O motor poderá escolher entre vários passados possíveis para os intervalos que permaneceram abertos. Uma vez confirmada, uma história fica estável.

O risco que merece o primeiro experimento é **publicar resultados coletivos impossíveis de realizar em conjunto**. Por isso o teste finito ganha uma tarefa própria, independente do desenvolvimento da vila. O segundo risco é usar os parâmetros de uma conversa de oito pessoas como orçamento para 50 anos. A revisão passa a priorizar o custo por pessoa-dia e por intervalo, a gravação, a primeira consulta fria e a repetição ao longo de décadas.

### Alcance dos materiais

- O [relatório](<../studies/AI-Fantasy-Pesquisa.md>) analisa quatro anexos da versão do plano em `b3678fc`. A revisão de motor descrita nos anexos é `0e047c5`. O texto publicado em Markdown conserva o conteúdo recebido com espaços ajustados nas divisórias das tabelas e delimitadores de código uniformes.
- O [ZIP original](<../studies/AI-Fantasy-Ensaios.zip>) inclui a versão Markdown recebida, a edição HTML, duas matrizes CSV, programas de pesquisa, resultados e a lista de integridade. Os 19 arquivos listados em `SHA256SUMS.txt` conferem com seus respectivos digests. A cópia da pesquisa em Markdown recebida fora do ZIP era idêntica à interna.
- A matriz em `fontes.csv` contém **241 alegações**. São 191 documentais, 16 sobre ensaios do estudo, 24 inferências ou contas, 8 hipóteses e 2 lacunas. As categorias são do autor do relatório. Várias linhas compartilham a mesma fonte. Em [PES-01](<prompts/PES-01.md>) caberá conferir originais, licenças e versões antes de transformar recomendações em parâmetros.
- Esta revisão coteja as propostas com o DAG, as tabelas do relatório e os resultados arquivados. Os programas anexos permanecem material de estudo. Não foram executados aqui. Nenhum resultado sintético mede o desempenho da vila, a naturalidade de uma pessoa simulada ou a frequência de um comportamento humano.

| Arquivo recebido | SHA-256 original |
| --- | --- |
| AI-Fantasy-Pesquisa.md | `fb054400e2a810b4fb55a9edfa782703f07ca6c31a05ffa9a5a1c95939a19c3a` |
| AI-Fantasy-Ensaios.zip | `afb800510577c3cbb5fa37f76c5515d0e0526af59215ff01e59654103ccc7128` |

## Decisões por frente

Cada linha liga a evidência ao controle mais simples que pode refutar a escolha. Os links R01 a R16 abrem o trecho correspondente da pesquisa. A [matriz detalhada](<../studies/AI-Fantasy-Pesquisa.md#matriz-de-fontes-e-rastreabilidade>) identifica origem, versão, localização, confiança e limites de cada alegação.

| Frente | O que passa a orientar o plano | Controle decisivo e limite de transferência |
| --- | --- | --- |
| [R01](<../studies/AI-Fantasy-Pesquisa.md#r01--the-sims-e-a-disputa-por-uma-oportunidade>) · Ofertas de interação em The Sims | LAR-02 e LAR-06 separam conhecer uma oportunidade, poder realizá-la e obter uma reserva. A cama e o turno usam recursos diferentes. | Confronte ação imediata e duas janelas. O protótipo e os relatos de versões comerciais não determinam o sorteio, o número de finalistas ou a autonomia da vila. |
| [R02](<../studies/AI-Fantasy-Pesquisa.md#r02--dwarf-fortress-continuidade-e-o-limite-das-biografias>) · Continuidade em Dwarf Fortress | ARQ-01 e REG-02 preservam identidade exposta, vínculos, circulação de artefatos e cadeia do rumor. | Compare avanço direto, previsão de totais e preenchimento com totais verdadeiros. As fontes descrevem continuidade seletiva. A recuperação integral de um passado oculto permanece sem demonstração. |
| [R03](<../studies/AI-Fantasy-Pesquisa.md#r03--o-que-vale-transferir-de-outras-simulações>) · Comparadores de programação | TEM-03, ECO-04 e USO-01 separam ordem da fila, entrega, aceite, pagamento e extensão declarativa. | Inverta a ordem de inserção. Desligue qualquer diretor externo e separe observação em código aberto de alegações sobre jogos fechados. Nenhum código de jogo é incorporado. |
| [R04](<../studies/AI-Fantasy-Pesquisa.md#r04--como-avançar-o-tempo-e-resolver-disputas>) · Tempo e aleatoriedade | TEM-01 a TEM-05 começam com busca linear, heap mínimo e referências de grade. Conflitos usam fases explícitas e sorteios por ocasião. | Compare eventos esparsos, simultâneos, densos e cancelados. A grade venceu a carga mais densa da amostra fechada do relatório. Uma fila que vence nesse ensaio pode perder com eventos gerados durante a execução. |
| [R05](<../studies/AI-Fantasy-Pesquisa.md#r05--arquivo-causal-retomada-e-décadas-de-dados>) · Arquivo histórico | ARQ-01 a ARQ-04 combinam fatos incrementais, blocos validados, fotos periódicas, manifesto e confirmação idempotente. | Compare com reprodução desde a origem. Interrompa antes e depois da publicação. Compressão em memória não mede tempo de disco, recuperação de energia ou capacidade da campanha. |
| [R06](<../studies/AI-Fantasy-Pesquisa.md#r06--quando-uma-necessidade-deve-ceder-a-outra>) · Necessidade e desejo | PSI-05 a PSI-07 e ECO-05 registram benefício por pessoa, dimensão, intervalo e causa. Aluguel pode satisfazer abrigo e deixar privacidade ou estabilidade em aberto. | Compare maior urgência, benefício marginal e piso social. Retire só o custo de romper uma promessa. As três diferenças de partilha são aritméticas de controle, sem valor universal. |
| [R07](<../studies/AI-Fantasy-Pesquisa.md#r07--o-que-a-pessoa-sabe-e-o-que-a-leva-a-agir>) · Crença, emoção e coragem | PSI-01 a PSI-03, MEN-04 e DIL-01 separam observação, raiz da notícia, cópia, crença, importância pessoal e custo de esperar. | Repita dez ecos e entregue uma correção privada. Compare ganho esperado e penalidade por risco. Uma emoção revista não altera o recibo que a causou. |
| [R08](<../studies/AI-Fantasy-Pesquisa.md#r08--até-onde-planejar-e-como-uma-técnica-se-espalha>) · Planos e transmissão | MEN-01, MEN-06, MEN-07 e TEC-01 partem da escolha local, plano curto e repertório conhecido. Inferir a mente alheia consome o mesmo orçamento de busca. | Exija que o plano de dois passos coincida com a enumeração quando couber. Se aumentar a profundidade não recuperar oportunidades fora da amostra, mantenha a opção mais barata. |
| [R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>) · Vida e domicílio | VID-01 a VID-07 e CUL-02 medem tempo sob risco, mudanças de elegibilidade, vínculos de cuidado e duração de estados. | Confronte contagens de coorte com trajetórias individuais. O saldo de duas vilas pode se manter apesar de nascimento, morte e viagem. Conservar só a soma eliminaria os três. |
| [R10](<../studies/AI-Fantasy-Pesquisa.md#r10--estoques-poder-de-compra-e-controle-do-moinho>) · Economia e distribuição | LAR-04, ECO-01 a ECO-09 e TEC-02 separam estoque, reserva, caixa, crédito, transferência, uso e benefício da técnica. | Compare recebimento pontual e tardio, cobrança dupla e permutação de ofertas. Uma economia pode conservar toda a moeda e ainda debitar a mesma prestação duas vezes. |
| [R11](<../studies/AI-Fantasy-Pesquisa.md#r11--quem-decide-quem-consegue-agir-e-quem-fica-no-registro>) · Poder e coerção | POD-01 a POD-03 e PAI-01 a PAI-05 distinguem mandato, aceitação livre, capacidade de imposição e consequência efetiva. Registre também resistência, família e agência de quem sofre coerção. | Compare sucessão contestada, ordem inviável e exercício de direitos após emancipação. Um processo individual não estima prevalência. O nome monarquia só descreve o que as regras produziram. |
| [R12](<../studies/AI-Fantasy-Pesquisa.md#r12--o-que-a-história-consegue-testar>) · Plausibilidade histórica | HIS-01 a HIS-05 usam um adaptador de observação por fonte. PAI-04 e MUN-05 abrem reservas próprias. Preserve a diferença entre dado ausente, zero e caso fora do universo. | Compare renda líquida e bruta, pessoas e vínculos, cuidado e trabalho formal. Uma única série agregada não identifica uma motivação privada. Registre perfis rivais. |
| [R13](<../studies/AI-Fantasy-Pesquisa.md#r13--o-que-uma-região-precisa-saber-para-projetar-o-próximo-ano>) · Informação perdida no resumo | APR-01 a APR-05, REG-06 e MUN-01 avaliam persistência, coortes, tabelas condicionadas e só depois modelos mais complexos. | Procure mundos de resumo igual e próximo resultado diferente. Compare a adoção intermediária e a cauda. Aumentar o número de campos pode piorar a previsão sem resolver a perda de informação. |
| [R14](<../studies/AI-Fantasy-Pesquisa.md#r14--é-possível-voltar-dez-anos-depois-e-descobrir-o-que-cada-pessoa-fez>) · Reconstrução | RET-00 define os casos exatos. REG-03 exige prova conjunta antes de comprometer terceiros. RET-07 testa cobertura, qualidade e custo com vida oculta. | Uma sequência possível prova existência. Para provar a lei condicional, confira massas e diversidade. Com falha técnica preserve a revisão, registre a tentativa e mantenha o domínio em avaliação. |
| [R15](<../studies/AI-Fantasy-Pesquisa.md#r15--o-que-cada-narrador-pode-saber>) · Narração | NAR-01 a NAR-07 usam primeiro fatos autorizados e regras descritivas. Decision 2 interpreta sob demanda e o modelo de texto encena. Congele a perspectiva no instante autorizado. | Compare sem chave, recusa, atraso e texto hostil. O adaptador deve tratar incerteza da resposta separada da ocorrência do evento. Verifique o contrato vigente antes de escolher recursos do provedor. |
| [R16](<../studies/AI-Fantasy-Pesquisa.md#r16--embutir-observar-e-recuperar>) · Integração e capacidade | USO-01, OBSERV-01 e ENT-01 a ENT-06 separam comandos tipados de consultas paginadas. Migração em cópia, versões explícitas e acesso local continuam prioritários. | Reenvie uma ordem após perder a confirmação, altere só o leitor e compare a próxima decisão. Um novo runtime só será discutido quando o perfil mostrar o trecho dominante. |

## O que muda no desenho das regras

### A decisão de uma pessoa

Uma ação nasce de uma oferta conhecida, do acesso, da duração e de uma necessidade percebida. O motor avalia também esperar. Preserve as opções recusadas e as que nunca estiveram disponíveis. Se um morador não compra uma casa, o histórico precisa permitir distinguir falta de dinheiro, preferência pelo aluguel, apego ao bairro ou desconhecimento da venda. Não deduza uma preferência de uma escolha sem alternativa.

Use como controle o valor esperado dos desfechos conhecidos, com importância própria e de terceiros, custo de atraso e custo de quebrar um princípio. Compare separadamente a tolerância ao risco e a aversão assimétrica à perda. O primeiro teste mantém os mesmos desfechos percebidos e varia a coragem. O segundo mantém coragem e varia experiência ou qualidade da informação. O terceiro introduz estresse, urgência e ameaça a uma pessoa valorizada. A convicção pode proteger a promessa mesmo quando o risco cresce.

| Contraste sintético | Resultado esperado antes da escolha | O que o controle detecta |
| --- | --- | --- |
| Dois blocos, cama e turno | Escolha imediata 18, sorteio justo em média 25,5, organização viável 33. Um bloqueio global reduz o máximo para 23. | Tempo de trabalho contado como se ainda ocupasse a cama. O máximo da enumeração serve ao avaliador. |
| Comer só ou repartir sob privação | Diferença de repartir de −1.000 com supressão total, +200 com piso social e +500 com compromisso. | Quando retirar só o compromisso muda o resultado, o vínculo importa mesmo com o peso social zerado. |
| Aprendizagem | Retorno imediato 3. Aula custa 2 e dá 60% de chance percebida de ganhar 10. O valor esperado do plano é 4. | Ler o fechamento de uma oficina antes de a aprendiz descobrir ou dar a ela o melhor resultado futuro com certeza. |
| Justiça após um dia | De 1.000 para 900 no controle de queda diária, em uma ou duas janelas com resto. A regra legada de duas metades conserva 1.000. | Abrir a interface ou dividir a jornada interfere no estado. Preservar o leitor legado. |

### Dinheiro, poder e memória

1. Com caixas de 150 e zero e dívida de 130, uma baixa de 60 deixa 90, 60 e 70. A mesma operação aplicada duas vezes deixa 30, 120 e 10. Os dois cenários somam 150 em moeda. Por isso o aceite confere identidade da operação, contrapartida e saldo da obrigação.
2. Ao vender o moinho, Lia pode transferir a propriedade e preservar um direito de trabalho. A ignorância de Tomás sobre a cláusula altera sua percepção. A data em que ele descobre o acordo não altera a vigência do direito.
3. No exemplo de produtividade, 40 unidades a 3 com custo de grão de 40 deixam 80 para repartir. A 2 por hora, reduzir a jornada de 20 para 10 horas leva salários e excedente de 40/40 a 20/60 antes de redistribuição. A tecnologia cria capacidade. A governança e os incentivos ajudam a explicar quem ganha.
4. O diagnóstico acompanha o mandato, a possibilidade material de impor ou de recusar uma ordem, os direitos e a efetividade. A classificação posterior descreve sucessão, veto, tributação e destituição. Uma sociedade dramatizada como monarquia continua regida apenas por esses fatos e regras.

### Comparações com a Terra

Antes de comparar uma campanha a uma série, reproduza no arquivo da simulação o processo de observação da fonte. Uma série de empregos formais conta vínculos. Uma amostra domiciliar observa um conjunto de lares. Um inventário pode excluir trabalhadores sem patrimônio. Separe dados de renda, riqueza líquida, trabalho de cuidado, mobilidade e sobrevivência. A pesquisa enumera as fontes e suas lacunas em R12. Conferir na edição escolhida as permissões para consultar, recalcular e redistribuir cada recorte.

Para um indicador previsto x e faixa histórica admissível [a, b], comece pela distância `máx(a − x, 0, x − b)`. Divida pela diferença substantiva definida para o indicador, eleve ao quadrado e componha uma perda com pesos declarados antes do ajuste. Mostre cada parcela, as ausências e as alternativas indistinguíveis. O acerto de renda não absolve erro de mortalidade ou coerção. Não use uma reserva de vila para concluir que guerra e emancipação já foram validadas.

## Controles exatos

### Verificar antes de publicar

Para cada história admissível, multiplique as probabilidades das escolhas sucessivas dadas as informações de cada data. Inclua a probabilidade de sobreviver ou esperar até o próximo evento quando isso for parte do modelo. Atribua massa zero se alguma restrição obrigatória falhar. Normalize sobre todas as continuações admissíveis. Um recebimento de boato fixa a existência da mensagem. A verdade do conteúdo só é obrigatória quando houver outra evidência que a estabeleça. Evite aplicar duas vezes o peso da mesma observação.

Em um domínio finito, seja h(t, s) a massa das continuações válidas a partir do estado s no instante t. No fim ela vale um para os estados permitidos e zero nos demais. Antes disso some, sobre todos os sucessores u, a transição direta P(s,u) multiplicada por h(t+1,u). Para h(t,s) positivo, use `P(s,u) × h(t+1,u) / h(t,s)` na escolha condicionada. O estado precisa carregar as restrições restantes. A expansão fica inviável quando esse estado cresce demais. A função só declara impossibilidade com prova suficiente.

No [caso da década](<../../ROADMAP.md#referência-finita>), quatro histórias permanecem possíveis. A massa do par CD é nove vezes a de DC. Na prova de 30 dias, os três perfis têm as mesmas margens de viagem, trabalho e cuidado. Os números abaixo vêm de `ponte_30.json`. Trate as massas como inteiros exatos, pois os numeradores excedem o intervalo inteiro seguro de um número JavaScript.

| Regra no caso de 30 dias | Numerador da massa aceita sobre 4³⁰ | Chance condicionada de cuidado no dia 16, aproximada |
| --- | ---: | ---: |
| Relato sem retratação | 40.703.631.919.100.928 | 39,1405% |
| Retratação recebida antes da escolha | 263.193.393.090.714.624 | 63,3840% |
| Controle com escolhas equiprováveis | 140.692.408.378.589.184 | 43,5132% |

O denominador comum é 4³⁰. Exija a igualdade das massas por propagação direta e por cálculo retrospectivo. Use o valor arredondado só na apresentação. O mesmo indivíduo pode ter doze dias de cuidado nos três perfis e responder de modo diferente no dia 16. Uma mudança de memória altera o conjunto de probabilidades da rotina mesmo com o mesmo total final.

### Decisão por resultado

| Resultado | Ação permitida | O que impede concluir |
| --- | --- | --- |
| Há uma trajetória testemunha | Usar como prova de possibilidade do prefixo verificado e conservar suas restrições. | Escolher sempre a primeira pode distorcer a frequência e apagar histórias raras. |
| A escolha condicionada passou no verificador | Publicar uma revisão conjunta com os recibos e as escolhas reaplicáveis. | Uma leitura posterior não pode reabrir a escolha. |
| A prova esgotou o domínio e a massa é zero | Mostrar o conflito mínimo e recusar a proposta ainda aberta. | Fatos externos confirmados ficam intactos. |
| O limite de operações foi atingido | Registrar inconclusivo, manter a revisão anterior e contabilizar o custo. | A ausência de candidato no prazo não prova impossibilidade. |
| Versão inesperada ou divergência na reprodução | Parar no primeiro desvio, guardar a prova e restaurar em cópia. | Nunca promover uma campanha parcialmente convertida. |

## Auditoria da revisão

A matriz `roadmap.csv` propõe 19 linhas P0, 13 P1, 13 P2 e 3 P3. As prioridades referem-se à revisão dos controles. As frentes P00 a P17 organizam a execução. O relatório original e `dag.json` conservam a fotografia recebida. A tabela de estado no [DAG vigente](<../../ROADMAP.md#dag>) é a referência para trabalhar após esta revisão.

| Marco | Nível | Tarefas necessárias, incluindo o marco | Interpretação |
| --- | ---: | ---: | --- |
| RET-00 | 3 | 4 | Só PES-01 e BASE-03 entram diretamente. BASE-03 inclui BASE-01. |
| LAR-07 | 11 | 20 | O primeiro mês ainda funciona sem a expansão de escala. |
| VIL-07 | 28 | 72 | A entrega da vila preserva a extensão anterior. |
| REG-03 | 36 | 87 | A prova exata chega pelo aprendizado antes do compromisso de totais. |
| RET-01 | 38 | 89 | A retomada reaproveita o contrato de restrições. |
| RET-07 | 44 | 97 | Permanecem os testes cegos e a comparação de custos. |
| ENT-06 | 53 | 125 | Todas as tarefas alcançam o parecer final. |

Foram mantidas as 232 dependências anteriores. As três novas são PES-01 → RET-00, BASE-03 → RET-00 e RET-00 → APR-01. Foram preservados os 77 contratos de aceite sem alteração proposta, com orientação contextual nos prompts. Outras 47 tarefas receberam um caso de quebra e um aceite complementares. A tarefa nova contém cinco testes e quatro critérios.

### Prioridades incorporadas

- **P0 · Base, calendário, compromissos e referência exata.** [BASE-01](<prompts/BASE-01.md>), [PES-01](<prompts/PES-01.md>), [BASE-03](<prompts/BASE-03.md>), [RET-00](<prompts/RET-00.md>), [BASE-02](<prompts/BASE-02.md>), [BASE-05](<prompts/BASE-05.md>), [TEM-01](<prompts/TEM-01.md>), [TEM-02](<prompts/TEM-02.md>), [TEM-03](<prompts/TEM-03.md>), [TEM-04](<prompts/TEM-04.md>), [TEM-05](<prompts/TEM-05.md>), [ARQ-01](<prompts/ARQ-01.md>), [ARQ-02](<prompts/ARQ-02.md>), [ARQ-03](<prompts/ARQ-03.md>), [LAR-03](<prompts/LAR-03.md>), [LAR-04](<prompts/LAR-04.md>), [LAR-05](<prompts/LAR-05.md>), [LAR-06](<prompts/LAR-06.md>), [LAR-07](<prompts/LAR-07.md>).
- **P1 · Percepção, economia e aceitação da vila.** [PSI-01](<prompts/PSI-01.md>), [PSI-02](<prompts/PSI-02.md>), [PSI-03](<prompts/PSI-03.md>), [PSI-05](<prompts/PSI-05.md>), [VID-07](<prompts/VID-07.md>), [MEN-06](<prompts/MEN-06.md>), [ECO-04](<prompts/ECO-04.md>), [ECO-09](<prompts/ECO-09.md>), [VIL-03](<prompts/VIL-03.md>), [VIL-05](<prompts/VIL-05.md>), [VIL-06](<prompts/VIL-06.md>), [VIL-07](<prompts/VIL-07.md>), [HIS-02](<prompts/HIS-02.md>).
- **P2 · Previsão, compromissos regionais e retorno.** [HIS-05](<prompts/HIS-05.md>), [APR-01](<prompts/APR-01.md>), [APR-03](<prompts/APR-03.md>), [REG-02](<prompts/REG-02.md>), [REG-03](<prompts/REG-03.md>), [REG-04](<prompts/REG-04.md>), [RET-01](<prompts/RET-01.md>), [RET-02](<prompts/RET-02.md>), [RET-03](<prompts/RET-03.md>), [RET-04](<prompts/RET-04.md>), [RET-05](<prompts/RET-05.md>), [RET-07](<prompts/RET-07.md>), [PAI-04](<prompts/PAI-04.md>).
- **P3 · Leitura sob demanda e isolamento.** [NAR-02](<prompts/NAR-02.md>), [NAR-03](<prompts/NAR-03.md>), [NAR-07](<prompts/NAR-07.md>).

## Revisão independente — 2026-12-18

A [auditoria de fontes](<research-audit-2026-12-18.md>) conferiu as referências que sustentam as
decisões de alto custo em R01, R02, R03 e R14. **Resultado:** as decisões de planejamento
continuam sustentadas no escopo que o relatório lhes atribui; nenhuma regra, parâmetro, prompt,
aresta ou nível mudou. O [ADR 0033](<../architecture/adr/0033-village-and-world.md>) segue
proposto. As conclusões valem como evidência de planejamento até uma proposta separada de
calibração.

**Conferência local.** Os 19 arquivos do ZIP conferem com o manifesto; a cópia publicada do
relatório conserva o conteúdo recebido depois de normalizar espaços e cercas; os 241 registros de
`fontes.csv` e as 125 tarefas de `roadmap.csv` fecham as contagens; os ensaios de R14 foram
reexecutados com os mesmos hashes; o DAG tem 125 tarefas, 235 arestas, 53 níveis, duas entradas,
uma saída e nenhum ciclo. O anexo compacto de
[deep-research.md](<deep-research.md>) é idêntico ao DAG vigente.

### Decisões de alto custo e testes que as refutam

| Proposta | Decisão mantida e tarefas | Força após a conferência | Alternativa mais barata | Teste que pode refutar |
| --- | --- | --- | --- | --- |
| P-01 | RET-00 antecipado e prova conjunta antes de efeitos externos; RET-00, REG-03, RET-05, APR-01. | Alta no domínio finito e na aritmética; baixa em custo e cobertura de 50 anos. | Guardar tudo e reexecutar direto, ou rejeição simples sem verificador. | Oráculo de seis alternativas e de 30 dias, massas pelos dois sentidos e teste cego E3. |
| P-02 | Oferta, disponibilidade, ação, reserva e consentimento separados; LAR-02, LAR-06, MEN-04, PSI-07, TEM-04. | Alta nas peças estruturais; baixa na regra final de seleção comercial. | Maior utilidade imediata com desempate fixo e fila FIFO sem reserva. | Cama e turno (18, 25,5, 33 e 23), 100 disputas simétricas, troca de IDs e ordem. |
| P-03 | Continuidade seletiva, sem prometer reconstrução; ARQ-01, REG-02, REG-04, RET-01 a RET-07. | Alta em que não há demo pública; alta nas advertências; baixa em qualquer algoritmo interno. | Simular tudo em detalhe e reexecutar, ou não oferecer modo comprimido. | E3/RET-07 cego e uma demonstração pública validada pelo mesmo simulador direto. |
| P-04 | Comparadores abertos servem de princípio e de teste, não do jogo original; TEM-03, ECO-04, USO-01. | Alta no fato documentado da revisão; baixa na transferência. | Heap mínimo e busca linear próprios, sem código externo. | Inserção invertida, cancelamento, empate, fim do dia e paridade com a referência. |
| P-05 | Análise externa, manuais e notas vivas são pistas e limites, não fórmulas; MEN-04, TEM-05, REG-02, LAR-06. | Baixa para a LifeSim; alta para efeitos específicos de patch notes; nenhuma para fórmula comercial. | Usar apenas notas oficiais da EA e testes locais. | Recuperar cópia datada da fonte; contrastar políticas de finalistas no mesmo caso local. |

### Hipóteses refutáveis

| Hipótese | O que a refutaria |
| --- | --- |
| H1: as duas vias exatas de R14 concordam e separam existência, distribuição, esgotamento e inviabilidade no domínio de RET-00. | Divergência entre enumeração e cálculo retrospectivo, massa errada ou exclusão de história válida no oráculo pequeno. |
| H2: a distinção entre oferta, acesso, reserva e consentimento altera decisões de forma observável em relação a uma política imediata. | Uma política mais simples cumprir E1/LAR-07 sem fome, bloqueio, alternância infinita ou perda de trabalho. |
| H3: não há demonstração pública de reconstrução integral validada pelo mesmo simulador direto. | Uma demonstração pública e reproduzível desse tipo, com cobertura e custo. |
| H4: os comparadores abertos sustentam propriedades delimitadas, não a função de decisão do jogo comercial original. | Acesso à implementação original correspondente ou demonstração de que o comparador reproduz a regra comercial. |
| H5: notas de patch, relatos de memória e análises externas não fixam a regra de seleção da IA de The Sims. | Fonte primária da regra de seleção ou teste direto que identifique a lei do jogo lançado. |
| H6: as páginas de 0.40.01 e 0.44.01 reproduzem o anúncio do desenvolvedor e não provam comportamento de reconstrução. | Texto original diferente do reproduzido ou teste em execução que estabeleça a reconstrução integral. |

### Correções e dependências

- **C-01.** R14 cita os algoritmos 2 a 4 de Hobolth e Stone; o correto é 2, 3 e 5, com a equação
  (2.9). A conclusão matemática não muda. Afeta a leitura de RET-00, RET-04 e REG-03.
- **C-02.** O e-mail de 1998 trata de prioridade e interrupção, não de “duração de certas
  interações”. Os relatos de seleção de The Sims não concordam entre si: Forbus e Wright (2001)
  falam em maximizar, Hopkins (2006) em sortear entre poucos finalistas e a análise externa de
  Sims 4 em dez ponderados. Nenhum número vira parâmetro; isso alcança LAR-06 e MEN-04.
- **C-03.** As páginas da wiki de 0.40.01 e 0.44.01 declaram GFDL & MIT; o repositório de Hopkins
  tem licença MIT; Motive.c continua com permissão de publicação e sem licença de reutilização.
- **C-04.** Revisões móveis foram fixadas ou delimitadas: FreeSO em `2cf94cc…`; OpenTTD mudou de
  `20261216-master-g2ca63d67b7` para `20261218-master-g237f71bc54` na consulta; Mesa, mas também
  NetLogo, Repast e MASON, exigem fixar versão e licença antes de portar.
- **C-05.** A URL citada da LifeSim retornou 404 em 2026-12-18 e o artigo saiu do índice de
  pesquisa; a alegação fica no máximo como hipótese de baixa confiança. Afeta MEN-04, TEM-05 e
  REG-02.
- **Dependências.** Nenhuma correção foi proposta. PES-01 tem APR-03 e RET-00 como sucessores
  diretos e 34 descendentes; RET-00 tem APR-01 e 33 descendentes. RET-00 continua “Aguarda”
  porque BASE-03 segue pendente; APR-03 continua “Aguarda” porque APR-02 segue pendente. Os
  candidatos de aresta examinados e recusados estão na [auditoria](<research-audit-2026-12-18.md>).
