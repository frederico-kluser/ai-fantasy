# ADR 0050 — Separar ascendência, criação e variação individual

- **Status:** Proposto
- **Data:** 2026-12-22
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0035](<0035-village-addressed-draws.md>),
  [ADR 0040](<0040-village-foundation-and-households.md>),
  [ADR 0044](<0044-village-life-stages-and-functional-capacity.md>),
  [VID-04](<../../planning/prompts/VID-04.md>)

## Contexto

Uma criança pode mudar de casa e de responsável sem perder a filiação
conhecida. O parentesco da fundação e o calendário de vida já dão ao motor
os identificadores e as datas necessárias para conferir esses vínculos.
Ainda falta distinguir o que é transmitido, o que exige um fato e o que
uma pessoa pode saber.

## Decisão

1. O documento `VillageFamily` v1 recebe uma coorte de VID-01 e as relações
   `PARENT` declaradas como ascendência na abertura. Cada genitor precisa
   ter atingido a idade adulta do perfil de VID-01 no nascimento do filho.
   O motor aceita a imputação gravada em VID-01 e recusa idade impossível
   ou sem dados suficientes para verificar o vínculo.
2. Adoção, filiação legal, convivência e cuidado têm fatos de início e fim
   independentes. Só a convivência é simétrica. Os responsáveis legais e
   adotivos precisam ter atingido a idade adulta ao assumir o papel. O motor
   recusa ciclos na união da ascendência e dos papéis parentais históricos,
   inclusive os já encerrados. Cuidar de quem um dia cuidou de você é válido.
3. Cada morador recebe duas sensibilidades sintéticas. O perfil 1 usa a
   média dos valores dos genitores, com ponto médio para cada contribuição
   ausente, e a combina com um sorteio individual endereçado por eixo.
   Só a ascendência declarada participa dessa conta. O documento guarda
   a base, o recibo de TEM-02 e o valor de cada eixo. O esquema exclui
   crenças, competências, moralidade e resultados sociais.
4. A leitura confere a coorte, o grafo, a ordem dos fatos e a reprodução
   integral dos recibos. A consulta histórica serve à inspeção do motor.
   Cada NPC precisa de evidência própria para conhecer uma relação.

## Consequências

### Positivas

- É possível reconstruir a mudança de responsável sem alterar as origens.
- O motor conserva o vínculo ou o fato que causou uma recusa.
- Os sorteios não dependem da posição dos irmãos na lista de entrada.

### Negativas e custos

- O documento v1 cobre a coorte de abertura. Entradas e saídas na população
  exigem integração com os eventos de vida de VID-05 e VID-06.
- O leitor refaz os sorteios e percorre o histórico. O custo de campanhas
  longas requer medição antes de usar o leitor em um caminho frequente.

### Riscos

Os dois eixos e seus pesos são hipóteses de um cenário sintético. Usá-los
como previsões sobre pessoas, como indicadores de aptidão ou como critérios
de acesso violaria o escopo. A filiação declarada pode estar incompleta.

## Alternativas consideradas

- Derivar tutela e convivência da ascendência impediria famílias de criação
  com responsáveis diferentes.
- Compartilhar um único sorteio por família apagaria a variação individual.
- Recalcular o perfil a cada mudança de casa alteraria o passado já aceito.

## Critérios de verificação

Os [testes do motor](<../../../packages/engine/src/village/family.test.ts>)
e o [caso reproduzível](<../../../eval/village/family/README.md>) cobrem
adoção, mudança de casa, irmãos, idades incompatíveis, ciclos e reabertura.
A repetição com cortes precisa conservar o hash e os recibos.

## Referências

- [R09, vidas, domicílios e migração](<../../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>), consulta em 2026-12-22.
- [Hipóteses, limites e contrato do perfil 1](<../../engineering/village-family.md>).
