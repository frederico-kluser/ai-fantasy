# Verificação da memória individual da vila

**2026-12-22 · PSI-01.** A [especificação](<../engineering/village-episodes.md>)
e o [ADR 0051](<../architecture/adr/0051-village-private-episodes.md>) separam
o histórico canônico dos recibos que uma pessoa pode recordar. O perfil de
teste é sintético, sem rede, IA ou relógio real. A base de implementação é
`223aded` (LAR-03), sincronizada com `6d092ac`. Arquivo, encontro, livro, impressões e projeção de memória
usam a versão 1.

## Verificação dos critérios

| Caso e entrada | Esperado | Observado |
| --- | --- | --- |
| Nascimento e mais 50 recibos, do segundo 100 ao 150 | O limite entre fatias não descarta o primeiro episódio. | 51 episódios no corte 150. Aos 7.300 dias o primeiro ainda tem fidelidade 3.333 e contagem 1. Reabrir o JSON reproduz a primeira leitura. |
| Empréstimo de 130 e pagamento de 60 | Esquecer o empréstimo preserva a obrigação e o arquivo. | A cópia do devedor perde o valor após três dias e sai da leitura aos 10.000 dias. A dívida e o direito valem 70, o saldo do devedor é 90 e a obrigação 0 continua vinculada ao fato 1. O hash do arquivo não muda. |
| Credor e devedor recebem versões distintas | A versão do credor não repõe detalhes perdidos pelo devedor. | Ao terceiro dia, o credor ainda vê a versão 8 e o valor 130. Consultar o apelido 1 na memória do devedor só retorna a impressão sem detalhes. Após esquecer, retorna `null`. |
| Relato em cadeia, com informante imediato identificado | A cópia fraca oculta a origem e a versão. | O recibo de 101 s começa com 7.999 pontos e nomeia o informante 1. Após dois dias sobram 2.666 pontos, sem nome, versão nem valor. Nenhuma das outras nove cópias aparece. |
| Autor de uma venda tem permissão, sem recibo | A permissão sozinha não gera percepção. | Nenhuma lembrança do autor. O arquivista vê o valor 7 em 199 s, antes da visibilidade da cláusula em 200 s. |
| Fragmento com contagem e termo, transmitido de imediato e um dia depois | Nenhum relato pode recuperar o termo. | A primeira cópia retransmitida guarda só a contagem com 4.000 pontos. A segunda tem 2.000 pontos e nenhum detalhe. |
| Duas leituras espaçadas de 12 horas e uma única após 24 horas | A observação intermediária não altera o resultado. | 6.666 pontos em 12 horas e 5.000 após 24 horas, com igualdade exata no corte comum. |

## Ciclo de testes

O primeiro vermelho detectou a ausência do módulo e das duas funções
públicas. Com a interface mínima, **13 dos 19 testes falharam**, inclusive a
reabertura, o sigilo, a dívida e o cenário integrado. A primeira execução com
a implementação encontrou uma suposição incorreta do teste sobre o livro.
A referência de LAR-04 fica em `obligation.deadline.id`. O cenário passou a
distinguir o id do fato e o id da obrigação. A execução seguinte passou nos
19 testes, em três arquivos, com um único worker no Mac mini.

## O sussurro e a retomada

Com as sementes de elenco 11 e de cena 23, a fala de 15 segundos começou em
25.200 s. O terceiro morador chegou seis segundos depois. O arquivo registrou
dois fatos e dois recibos. No corte 25.215 s o ouvinte tinha cinco detalhes,
e o recém-chegado tinha zero episódios. Em 284.400 s, três dias após a
emissão, a memória do ouvinte tinha 2.500 pontos de fidelidade e nenhum
detalhe.

| Comparação de replay | Inicial | Final |
| --- | --- | --- |
| Arquivo antes e depois das consultas | `45aa7c23faa9f0f8` | `45aa7c23faa9f0f8` |
| Memória em 25.215 s antes e depois de reabrir | `175bf2e10232658a` | `175bf2e10232658a` |

As leituras previstas encerraram a execução sem divergência. O processo
do observador levou 1,1 s, incluindo a inicialização. A primeira execução
verde dos 19 testes levou 4,22 s no Vitest, com pico observado de 394 MiB
no monitor externo. Após refatoração, os mesmos testes passaram em 5,13 s,
com pico de 415 MiB. A média das duas execuções verdes foi 4,675 s. O p95
empírico por posto superior foi 5,13 s. As duas amostras descrevem a suíte
focada e são insuficientes para estimar o desempenho de uma campanha.

O ESLint terminou sem avisos nos sete arquivos TypeScript alterados. O
Prettier formatou os arquivos e `npm run typecheck --workspace @ai-fantasy/engine`
passou nas três configurações do motor.

## Reprodução

Na raiz, com Node 24 e dependências instaladas, execute o
[cenário do sussurro](<../../eval/village/episodes/README.md>) e os testes
focados.

```bash
node scripts/eval/village-episodes.ts
npx vitest run --project engine --project scripts src/village/episodes.test.ts src/index.test.ts scripts/eval/village-episodes.test.ts --maxWorkers=1
```

## Limites e reversão

O teste verifica o contrato de leitura e a preservação de referências.
A calibração do esquecimento é sintética. Não há estimativa para o custo de
uma campanha completa de cinquenta anos. A revisão de crenças e o uso de
uma lembrança em decisões futuras pertencem aos consumidores do estado.

Para reverter, remova a API acrescentada por PSI-01 e os usos do índice
derivado. Os documentos originais de ARQ-01, ARQ-02 e LAR-04 continuam
legíveis. Conserve os registros pessoais de recebimento junto de sua revisão.
