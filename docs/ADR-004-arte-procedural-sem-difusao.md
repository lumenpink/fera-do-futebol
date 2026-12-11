# ADR-004: Arte Procedural e Áudio Sintetizado, sem Difusão nem RTX

- **Status:** Aceito (2026-12-11)
- **Escopo:** Pipeline de produção visual e sonora do jogo.

---

## Contexto

A especificação original previa gerar os 32 quadros do Pedro e os cenários
com ComfyUI/ControlNet (OpenPose/Lineart) numa RTX 3060 Ti, com limpeza
manual em Krita/Inkscape, e compor as trilhas manualmente em DAW. Em
2026-12-11, no projeto Ayvu, a experiência com esse pipeline foi avaliada
como frustrante e o ComfyUI foi arquivado em favor de imagem-herói
aprovada + edição. O Fera do Futebol herdava o mesmo plano sem ter
registrado a lição.

Além disso, o estilo do jogo é rabisco de caderno: geometria simples,
traço expressivo, paleta curta. É exatamente o tipo de arte que código
desenha bem — e a animação que o jogo pede (corpo respondendo a
velocidade e inclinação da rampa) é contínua, não uma sequência de
quadros fixos.

## Decisão

1. **Nenhuma etapa de difusão no caminho crítico.** Nada de ComfyUI,
   ControlNet ou RTX para produzir assets do jogo. Tudo é gerado neste
   terminal, por código versionado no repositório.
2. **Arte procedural vetorial:** terreno desenhado da polilinha de colisão
   com jitter de nanquim semeado; fundo de caderno gerado; entidades como
   desenhos transformáveis (`SPEC-003`).
3. **Pedro como paper-doll procedural:** partes animadas por estado,
   velocidade e ângulo da rampa. Sem spritesheet.
4. **Áudio sintetizado por script:** SFX e loops chiptune gerados de forma
   reprodutível (`SPEC-003` §4), sem DAW manual como dependência.
5. **Plano B visual, se o boneco vetorial não tiver charme suficiente no
   M4:** gerar **uma** imagem-herói do Pedro, aprovar com a Lumen, e
   recortá-la em partes texturizadas do mesmo rig. Um herói consistente,
   nunca dezenas de quadros soltos para limpar.

## Alternativas Consideradas e Rejeitadas

* **ComfyUI + ControlNet OpenPose na RTX (plano original):** rejeitado
  pela experiência do Ayvu, pela inconsistência entre quadros e pelo
  custo de limpeza manual. Também criaria uma dependência de hardware
  fora do terminal de desenvolvimento.
* **Sprites desenhados à mão quadro a quadro:** charme garantido, mas
  custo de produção alto e animação surda à física (não responde a
  velocidade/inclinação). Fica como refinamento opcional pós-lançamento.
* **Biblioteca de assets prontos:** estilo genérico, contra a identidade
  de rabisco de caderno que é a alma do jogo.

## Consequências e Árvore de Decisão para a Natasha

* **Positivas:** pipeline inteiro reproduzível com `cargo`/scripts neste
  terminal; arte e colisão nunca desalinham; animação acoplada à física;
  zero dependência de GPU ou de serviço externo.
* **Risco assumido:** o boneco procedural pode ficar "duro" se os
  parâmetros de animação forem preguiçosos. A mitigação é tratar animação
  como sistema (frequência por velocidade, squash/stretch, inclinação por
  aceleração) e validar no playtest do M1/M4 — antes de cogitar o plano B
  do herói texturizado.
* Se um dia houver vontade de explorar estilo com difusão, que seja fora
  do caminho crítico e com o resultado convertido em partes do rig —
  nunca como fonte de quadros soltos.
