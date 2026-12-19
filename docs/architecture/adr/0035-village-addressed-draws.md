# ADR 0035 — Sortear por endereço estável e isolar domínios da vila

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>), TEM-02, D-36 a D-43,
  [contrato da vila](<../village.md>) §3.4 e §8,
  [sorteios endereçados](<../../engineering/village-draws.md>)

## Contexto

A vila tem muitas ocasiões simultâneas numa mesma campanha: choques comuns,
decisões individuais, escolhas condicionadas, desempates, encontros e
tentativas privadas de busca. O gerador em oito fluxos sequenciais do modo de
conversa é adequado à fatia, mas uma chamada extra em `choice` desloca as
próximas daquele fluxo. Inserir uma leitura, abrir um inspetor, ramificar ou
tentar e descartar uma reconstrução não pode alterar os sorteios ainda comuns.
Paralelamente, experimentos pareados precisam que a chuva da mesma bacia e dia
seja idêntica nos dois lados, enquanto decisões e contratos exclusivos de um
lado têm causas próprias.

## Decisão

1. **Endereço, não cursor.** Cada sorteio tem um endereço canônico de 128 bits:
   versão (2), domínio (8), propósito (8), entidade (32), segundo da campanha
   (32), ocorrência semântica da causa estável (24), posição local (16) e
   tentativa de rejeição (6). Os campos têm ordem e palavras fixas. A entidade
   é o id direto; não se usa hash de 32 bits de um identificador arbitrário.
   Valor que não caiba na largura é recusado antes de qualquer truncamento; o
   perfil pede uma versão nova quando o espaço não bastar.
2. **Chave separada e campanha pareada.** O gerador é Philox4x32-10 com uma
   chave de campanha de 64 bits em duas palavras u32. O ramo identifica arquivo
   e cache, não a chave. Os lados de um par controlado usam a mesma chave para
   as ocasiões correspondentes; um filho ou contrato exclusivo ganha causa e
   entidade próprias. O suporte mudou, a escolha não é forçada igual.
3. **Sorteio sem viés e recibo.** O teto de aceitação é
   `2³² − (2³² mod bound)`; rejeita-se `word ≥ teto`; cada tentativa muda só o
   campo `attempt`; o limite é 64 e o esgotamento é um erro tipado. O recibo
   registra chave, endereço, especificação, limite, tentativa, teto, palavra,
   resultado, suporte, massa e próximo endereço. Escolhas ponderadas nunca
   escolhem peso zero. Leitura e pré-visualização são puras; `claimDraw` grava
   o recibo e recusa pedido diferente no mesmo endereço.
4. **Domínios.** `SHARED_SHOCK`, `DIRECT_CHOICE`, `CONDITIONED_CHOICE`,
   `PRIVATE_SEARCH`, `TIE_BREAK` e `ENCOUNTER` têm códigos estáveis. Tentativa
   privada não compartilha endereço com o mundo; repetir ou descartar não
   avança outro sorteio. O observador não sorteia.
5. **Versão e preservação.** O perfil novo nasce na versão 1. O sorteio do modo
   de conversa (`sfc32`, oito fluxos e o forçado registro) permanece intacto.
   Os vetores publicados do Random123 e um oráculo independente em `BigInt`
   fixam o gerador no repositório.

## Consequências

### Positivas

- Inverter a ordem de cadastro ou de iteração, inserir uma leitura ou abrir o
  inspetor não desloca nenhum sorteio comum.
- Um experimento pareado compartilha a chuva por endereço sem compartilhar as
  decisões; a variância da diferença pode cair sem forçar escolhas iguais.
- Uma tentativa de reconstrução descartada vive em domínio isolado e não altera
  o mundo nem os próximos sorteios.
- O recibo completo torna cada resultado auditável e reproduzível sem a rede,
  chave ou modelo.

### Negativas

- O endereço exige catálogo estável de domínios e propósitos e uma causa estável
  única por entidade e segundo; o chamador precisa verificar a unicidade.
- O perfil de 32 bits de segundo cobre cerca de 136 anos; outro horizonte pede
  versão nova.
- A independência estatística não decorre da chave: cada domínio precisa de
  comparação com referência e, se o custo importar, medição própria.

## Alternativas consideradas

- Reutilizar os oito fluxos `sfc32` do modo de conversa: barato, mas uma
  chamada extra desloca o restante e exige restaurar cursors por pessoa.
- Um fluxo por entidade: reduz o alcance, mas ainda depende da ordem e do
  número de chamadas anteriores.
- Endereço por hash de 32 bits do identificador: produz colisões e contradiz a
  exigência de zero colisão nos limites.

## Critérios de verificação

- Os vetores de `eval/village/draws/reference.json` (Random123 KAT, três
  vetores) coincidem com o motor e com o oráculo `BigInt`; 4.096 palavras,
  2.048 endereços e 1.024 sorteios não divergem.
- Endereços de fronteira e tentativas 0 e 63 têm contadores distintos; campo
  acima da largura é `ADDRESS_OVERFLOW`; versão desconhecida é recusada.
- Na inversão da ordem, o livro canônico é igual; leitura passiva e busca
  privada deixam a chuva compartilhada igual; mudar uma decisão mantém o choque
  comum.
- Peso zero nunca é escolhido; resultado fora do suporte não ocorre; limite de
  rejeição esgotado devolve `REJECTION_LIMIT_EXCEEDED`; pedido diferente no
  mesmo endereço devolve `DRAW_CONFLICT`.

## Reversão

Retirar `philox.ts` e `draws.ts` e suas exportações não altera o modo de
conversa nem os formatos legados. Recibos e vetores já gravados permanecem
legíveis como dados; uma regra nova que mude um vetor exige versão nova do
gerador e novo ADR.
