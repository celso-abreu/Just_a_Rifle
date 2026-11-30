# Changelog — Just a Rifle

Histórico consolidado de evolução do mod (anteriormente *Blackpowder Legacy*, rebatizado para **`Just a Rifle`** / `just_a_rifle` na `v0.9.0` com foco casual em uma única arma polida nos mínimos detalhes).

---

## `v0.13.0` — Novas Funcionalidades (Minor) (2026-11-29)

### Novidades
- **`storage`:** armory display & storage + private Dev / public Community architecture (`0584387`)

### Manutenção & Infraestrutura
- **`repo`:** restore single-repository checkpoint (3db4a08) (`820fe11`)

---

## `v0.12.0` — Cavalaria & Alforjes: Coldre de Sela 3D, Recarga em Baús de Carga, Tiro Montado e 15ª Conquista (2026-11-22)

### Novos Sistemas de Jogo (`src/cavalry.rs`, `src/server.rs`, `src/pose.rs`, `src/hud.rs`, `src/exploration.rs`, `src/lib.rs`)
- **Coldre de Sela 3D (`just_a_rifle:saddle_scabbard`):** montarias seladas (**Cavalo, Mula, Burro, Camelo, Cavalo-Esqueleto e Cavalo-Zumbi**) agora comportam uma **Winchester 1873** presa diagonalmente ao flanco da sela em 3D (com o cão refletindo câmara armada vs. vazia e oscilando sutilmente conforme a passada do animal). Guarde, saque ou troque de rifle com a tecla **`[G]`** (remapeável em *Opções > Controles*) montado ou a pé (`<= 3,6 m`), ou com **Agachar + Clique Direito** a pé com a Winchester em mãos sem bloquear o inventário vanilla da montaria (`Agachar + Clique Direito` de mãos vazias continua abrindo a sela/baú normalmente). Preserva munição exata (`0..=8`), encantamentos e nome customizado entre salvamentos, caindo intacta no mundo caso a sela seja removida ou a montaria morra.
- **Alforje de Munição (Recarga Direta de Animais de Carga):** quando os cartuchos `.44-40` acabam no inventário pessoal, apertar **`[R]`** montado ou ao lado (`<= 3,5` blocos) de uma **Mula, Burro, Lhama ou Lhama de Comerciante** com baú puxa cartuchos `.44-40` diretamente dos alforjes (via `ENTITY_ITEMS` + transação atômica `HostTransaction`) sem desmontar nem abrir tela de inventário, somando a reserva disponível ao contador do HUD e ao tooltip do rifle.
- **Balística de Cavalaria & Cadência de Galope:** proteção em 3 camadas contra fogo amigo acidental na própria montaria (avanço do raio da boca do cano além da cabeça/pescoço da montaria quando a linha de visada está livre, passagem contínua em `Hooks::projectile_impact` preservando velocidade/perfuração/ricochete, e proteção de passageiros no mesmo Camelo), além de oscilação orgânica em 3 tempos sincronizada à velocidade do galope que estabiliza ao parar na sela ou focar na mira de ferro (**ADS**).
- **Assustar Equinos Selvagens & 15ª Conquista (`Cavalaria da Fronteira` / `Rough Rider`):** disparos secos assustam cavalos, burros e lhamas **não-domados** próximos (`<= 18` blocos, relincho + recuo/fuga da origem do estampido), enquanto montarias domadas e a montaria do atirador mantêm a calma; abater um monstro hostil com um disparo da Winchester montado em movimento desbloqueia a nova conquista **`just_a_rifle:rough_rider`**.

---

## `v0.11.4` — Botões de Madeira como Gatilho de Uso Único (Acionam e Quebram em Seguida) (2026-11-22)

### Correções & Ajustes (`src/ballistics.rs`, `src/world_fx.rs`, `src/server.rs`, `src/constants.rs`)
- **Botões de Madeira / Bambu / Fungo (`PressAndShatterFragile`):** disparos frontais (`dot >= 0,25`) agora afundam o botão contra o suporte (`powered=true`), tocam o clique mecânico (`block.wooden_button.click_on`), sustentam um pulso curto de Redstone por `4 ticks` (`0,20 s` / `2` ticks de Redstone — suficiente para portas, pistões, repetidores, ejetores e TNTs) e logo em seguida despedaçam o botão limpando a energia forte do bloco de suporte.
- **Sabotagem lateral (`ShatterFragile`):** tiros laterais de raspão (`dot < 0,25`) arrancam o botão de madeira sem pressioná-lo, permitindo desarmar mecanismos sem acionar a Redstone; botões maciços de pedra e pedra-negra polida permanecem reutilizáveis (`20 ticks`).

---

## `v0.11.3` — Correção Definitiva de Botões, Alavancas, Perfuração, Ricochete & Headshots em Singleplayer (2026-11-22)

### Correções & Ajustes (`src/server.rs`, `src/world_fx.rs`, `src/ballistics.rs`, `src/lib.rs`, `src/exploration.rs`)
- **Botões (`*_button`) & Alavancas (`minecraft:lever`) de parede e livres:** corrigido o bug em que `entity.velocity(host)` retornava `Some([0.0, 0.0, 0.0])` durante `Hooks::projectile_impact` (quando o motor Horizon move projéteis `Thrown` para `removed`) e em que `tick_active_bullets` pulava o 1º tick de voo (`0 -> 15 m`); projéteis agora preservam `last_vel` / `last_rot`, casam diretamente por `event.projectile`, incluem o envelope 3D do cabo inclinado da alavanca e alinham a saída do cano à linha de mira (`eye.y - 0.02`).
- **Singleplayer (`event.owner == 0`):** recuperado o `shooter_eid` real do jogador anfitrião no servidor integrado, destravando perfuração de folhas/vidraças/teias de aranha, ricochetes rasantes em pedra/metal, multiplicador `1.5×` de headshot, hitmarkers e conquistas balísticas em modo solo.

---

## `v0.11.2` — Correções & Ajustes (Patch) (2026-11-28)

### Correções & Ajustes
- **`ballistics`:** raycast outline shapes for buttons, levers, and cobwebs (`c47078e`)

### Manutenção & Infraestrutura
- **`pages`:** remove SHA-256 copy button from download page (`96b9657`)

---

## `v0.11.1` — Poses em 3ª Pessoa (Repouso, Corrida & Mira ADS), Remoção do Som de Flecha e Versionamento SemVer Automático

### Correções & Ajustes (`src/lib.rs`, `src/client_audio.rs`, `assets/just_a_rifle/items/winchester_1873.json`)
- **Poses em 3ª pessoa (`F5`, boneco da GUI & Multiplayer):** alinhamento da coronha ao ombro na mira ADS com guarda-mão apoiado pela mão secundária, porte relaxado na cintura fora de mira e porte transversal junto ao peito durante corrida (*high-port*), suportando destros, canhotos e mão secundária sem atravessar o torso.
- **Remoção do som vanilla de flecha (`entity.arrow.hit_player`):** impactos à distância agora tocam exclusivamente o feedback acústico dedicado do rifle (`winchester_headshot_ding`), eliminando o som de arco/flecha.

### Infraestrutura & Versionamento (`tools/semver_release.py`, `.github/workflows/pages.yml`)
- **Versionamento Semântico (`MAJOR.MINOR.PATCH`) automatizado:** sincronização automática de `Cargo.toml`, `horizon-mod.toml`, `README.md`, `CHANGELOG.md`, `docs/index.html`, `docs/build-info.json`, GitHub Releases e GitHub Pages a cada merge na `main` com base em *Conventional Commits* (`feat!:`/`BREAKING CHANGE:` → `MAJOR`, `feat:` → `MINOR`, `fix:`/`perf:`/`refactor:` → `PATCH`), além de cache-busting `?v=<sha256>` no download do `.hmod`.
- **Página de download minimalista (`docs/`):** layout refinado em tela única (`efe7bcc`).

---

## `v0.11.0` — Sistema de Áudio Espacial 3D (`48 kHz`), Reatividade de Mundo (TNT, Folhagens, Escudos, Velas & Sculk), Calor do Cano, Proteção de Reparo e Modularização

### Sistema Acústico 3D & Multiplayer (`src/client_audio.rs`, `src/server.rs`, `23` `.ogg` `48 kHz`)
- **Áudios 3D Mono `48 kHz` com atenuação espacial OpenAL real:** padronização de todos os **23** arquivos `.ogg` em `48 kHz` (`21` Mono espaciais + `2` Stereo locais de manuseio em 1ª pessoa), eliminando som sem atenuação em multiplayer, além de cancelamento/fade suave via `SoundRef` ao interromper inspeção, saque ou recarga.
- **Passagem balística (`crack` supersônico + `whiz` Doppler) & Eco ambiental:** projéteis que passam perto de jogadores disparam estalo supersônico N-wave (`>= 2,2` blocos/tick) ou assobio subsônico no instante exato de maior aproximação; disparos sondam luz do céu e teto para emitir reverberação de caverna/interior (`winchester_echo_cave`) ou eco aberto de vale (`winchester_echo_open`) com atraso de velocidade do som (`340 m/s`), acompanhados de concussão opcional em ambientes fechados (`audio.concussion`, **33 opções** no menu Config).
- **Impactos em corpo vs. armadura/escudo & Foley 3D remoto:** impactos em entidades distinguem tecido desprotegido (`winchester_impact_flesh`), armaduras metálicas e bloqueio de escudo (`winchester_impact_armor`), enquanto observadores em multiplayer ouvem recarga, ciclo de alavanca e cápsulas `.44-40` quicando no chão a partir da culatra de jogadores próximos.

### Interações Físicas de Mundo, Combate & Sobrevivência (`src/world_fx.rs`, `src/ballistics.rs`, `src/exploration.rs`)
- **Perfuração de obstáculos finos (`<= 2` blocos) & Ricochete rasante (`<= 25°`):** balas `.44-40` atravessam copas de folhas (`72%`), vidraças estilhaçadas (`78%`) e teias de aranha cortadas (`80%` da velocidade retida), além de ricochetear até `1` vez em impactos rasantes contra Metal/Pedra dura seca (`42%` da velocidade, gerando faíscas e o assobio Doppler `winchester_bullet_whiz`).
- **Física direcional & posicional em Alavancas, Botões, Lanternas, Vagões & Cápsulas:**
  - **Alavancas (`minecraft:lever`):** só alternam quando o projétil atinge a **haste** (nunca a base de pedra) empurrando-a na direção real do curso mecânico (para baixo quando levantada na parede, para cima quando abaixada, ou ao longo do eixo no piso/teto), propagando sinal Redstone ao bloco de suporte.
  - **Botões frágeis vs. rígidos (`*_button`):** botões de madeira/bambu/fungo se despedaçam no impacto `.44-40`, enquanto botões maciços de pedra/pedra-negra polida suportam o tiro e acionam pulso Redstone de `20` ticks apenas em disparos frontais que empurram o botão contra o suporte.
  - **Lanternas penduradas & Correntes:** acertar o engate superior (`>= 58%`) ou a corrente vertical logo acima derruba o item da lanterna intacto com faíscas metálicas; acertar o corpo de vidro estilhaça a lanterna num clarão de chamas e fumaça.
  - **Vagões de ferro & Cápsulas `.44-40` por superfície:** tiros em vagões de ferro (`minecart`, `chest_minecart`, `furnace_minecart`, `hopper_minecart`) ricocheteiam na caçamba metálica e empurram o vagão pelos trilhos em vez de quebrá-lo em item num só tiro; cápsulas ejetadas deslizam sobre **Gelo** e amortecem sem quicar em **Neve/Lama/Lã**.
- **Ignição balística de TNT & Detonação de `tnt_minecart` (`14ª` Conquista):** tiros secos acendem blocos `minecraft:tnt` com pavio curto (`18` ticks) e detonam vagões de dinamite instantaneamente, desbloqueando **`Barril de Pólvora` / `Powder Keg`** (`just_a_rifle:powder_keg`).
- **Física dupla em velas (pavio vs. cera):** tiros de raspão no pavio superior apagam a chama intacta (`Tiro de Salão` / `Candle Snuffer`), enquanto tiros em cheio no corpo ou base da vela estouram a cera em partículas coloridas da própria vela sem largar o item.
- **Impacto pesado em escudos, vibrações Sculk/Warden & Espólio de Illagers:** bloqueio em escudo aplica recuo físico e desgaste balístico (`6..10` pontos) sem falso hitmarker de headshot; disparos e impactos emitem `minecraft:projectile_shoot` e `minecraft:projectile_land` atribuídos ao atirador (respeitando `#minecraft:dampens_vibrations`); Saqueadores e outros Illagers abatidos pela Winchester deixam cair cartuchos `.44-40` escalados com *Saque* (*Looting*).
- **Aquecimento do cano & Têmpera na água:** cadência rápida aquece progressivamente o cano octogonal, gerando fios de fumaça acima da massa de mira e vapor chiando (`block.lava.extinguish`) ao mergulhar o cano quente na água.
- **Proteção de integridade da munição (`ItemStack::damage`):** bloqueio de reparo em Rebolo, combinação em bancada/inventário/Crafter, *Remendo* (*Mending*, `xp_repair_ratio = 0.0`) e reparo por material na Bigorna, preservando munição exata ao renomear a arma.

### Manutenção Estrutural, Ciclo de Vida WASM & Localização `pt_pt`
- **Modularização de `src/lib.rs` (`-1.012` linhas):** extração limpa de `src/client_audio.rs` e `src/hud.rs`, deduplicação da física de ejeção de cápsulas em `src/world_fx.rs`, passo único por tick de servidor em `tick_pending_impacts` / `tick_reload_sessions`, limpeza completa de todas as tabelas estáticas ao sair de mundos e poda periódica de jogadores/entidades desconectados.
- **Tradução `pt_pt.json` & Verificador endurecido:** suporte completo a Português Europeu (`en_us`, `pt_br` e `pt_pt` com `141` chaves sincronizadas), créditos completos dos `23` áudios em `SOUND-CREDITS.md`, remoção dos scripts legados `tools/decompile/` e novas checagens automáticas de paridade de versão/áudio/documentação em `tools/verify_assets.py`.

---

## `v0.10.0` — Balística `.44-40` & Headshots, Poses 3D em `F5`/Multiplayer, HUD de Reserva, Tooltips Inteligentes, LOD 3D, Água, Alvos Reativos, Config (31 Opções) e Conquistas

### Balística Terminal `.44-40` & Headshots (`src/ballistics.rs`)
- **Dano base `.44-40` elevado para `14.0` (`7` corações) + Headshot `1,5×` (`21.0` = `10,5` corações):** interseção geométrica 3D sub-tick raio-AABB (`is_ray_headshot_on_box`) compensa projéteis rápidos (`15,0` blocos/tick = `300 m/s`), garantindo abate limpo em 1 disparo na cabeça em Esqueletos, Zumbis, Creepers e Aranhas (`20 HP`) mesmo a `50 m`.
- **Queda suave de dano em longo alcance (`> 40 m`):** curva Hermite (`smoothstep`) aplicada em `Hooks::living_damage_pre`, mantendo `1,00×` até `40 m` e decaindo suavemente até `0,72×` acima de `110 m`.
- **Feedback de Headshot & 13ª Conquista:** explosão cranial de partículas `minecraft:crit`, confirmação harmônica dupla no cliente (`SYNC_HEADSHOT_CONFIRM`), marcador visual duplo carmesim-dourado no HUD e conquista **`Bem Entre os Olhos` / `Between the Eyes`** (`just_a_rifle:between_the_eyes`, `goal`, `65 XP`).

### HUD de Reserva `.44-40` & Tooltips Inteligentes (`Hooks::item_tooltip`)
- **Contador de reserva com mini-ícone `.44-40`:** o painel ocidental no HUD (`8 / 8 │ [ícone .44-40] 36`) contabiliza em cache de `20 Hz` todos os cartuchos `.44-40` no inventário principal + mão secundária, exibindo **`∞`** dourado no modo Criativo (configurável em `hud.show_reserve`).
- **Tooltips dinâmicos (`en_us` / `pt_br`) sem durabilidade crua:** `Hooks::item_tooltip` oculta a linha enganosa `"item.durability"` (`92 / 100`) do `F3+H` em qualquer idioma e exibe munição no tubo + reserva, dados balísticos (`14 Dano / 21 Cabeça · 120 DPM · Queda >40m`) e **as teclas atuais remapeadas ao vivo** (`[Botão Direito]`, `[R]`, `[I]`, `[F]`) via `host.mod_key` e `TextContent::Keybind` (configurável em `hud.rich_tooltips`).

### Poses Dinâmicas de Braços em 3ª Pessoa (`F5` & Multiplayer)
- **4 poses customizadas de duas mãos (`ArmPosesRegistrar`) + sincronização `RifleThirdPersonSync`:** jogadores em `F5` e jogadores remotos no multiplayer alternam naturalmente entre porte baixo de duas mãos em repouso (`hip_ready`), guarda cruzada ao correr (`sprint_carry`), mira alinhada à cabeça `[head.xRot, head.yRot]` no ADS (`CrossbowHold`), acionamento da alavanca pós-disparo (`lever_cycle`), recarga tiro a tiro na janela lateral (`reload`) e braço livre com rifle na bandoleira das costas (`ArmPose::Empty`), com espelhamento completo para canhotos.

### Identidade do Pacote, Config de 31 Opções, Exploração, Água, Alvos Reativos & Performance LOD 3D
- **Ícone oficial `icon.png` (`256×256`) & Manifesto completo:** emblema ocidental em latão renderizado deterministicamente (`tools/make_textures.py`, `< 35 KiB`) a partir do modelo 3D real da Winchester 1873 + cartucho `.44-40`, além de `homepage`, `issues` e `credits` preenchidos em `horizon-mod.toml`.
- **Página `Options > Mods > Just a Rifle > Config` com 31 opções categorizadas:** organizada visualmente em `[Áudio]`, `[Retorno]`, `[Controles]`, `[Câmera]`, `[HUD]` e `[Mundo]`.
- **Exploração & 13 Conquistas:** injeção determinística via `Hooks::container_loot_filled` (zero conflito com outros mods) em Minas Abandonadas, Postos de Saqueadores, Mansões, Dungeons e Pirâmides, acompanhada de árvore completa com **13 conquistas** e recompensas de XP.
- **Comportamento na Água & Alvos Reativos no Mundo:** falha úmida de pólvora negra submersa (`winchester_misfire_wet`) sem gastar munição, arrasto hidrodinâmico + rastro de bolhas em projéteis, sinos badalando à distância, carrilhão musical na mosca (`15`) do `minecraft:target`, apagamento de velas acesas no tiro e estilhaçamento de vidraças, vasos e estalactites.
- **LOD 3D & Otimização WASM:** malhas dedicadas de 40 elementos (`winchester_1873_lod` e `winchester_body_lod`) eliminando travamentos de BSP na GUI/inventário, remoção lossless de faces internas ocultas (`-22%` quads em 1ª pessoa) e caches `20 Hz` na fronteira WASM.

---

## `v0.9.0` — Rebrand para *Just a Rifle*, Rig Articulado, Efeitos Físicos e Modularização

### Identidade & Arquitetura
- **Novo nome e namespace (`just_a_rifle`):** migração completa do manifesto (`horizon-mod.toml`), crate (`just-a-rifle`), pastas `assets/just_a_rifle/` e `data/just_a_rifle/`, canais de rede, aba criativa, legendas (`pt_br` / `en_us`), scripts `tools/` e pacote **`just_a_rifle.hmod`**, assumindo oficialmente a proposta casual de **arma única**.
- **Horizon SDK `f1bb66f`:** atualizado para o SDK assinado `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` (`Nightly 2026-11-22`).
- **Código modularizado em `src/`:** o antigo `src/lib.rs` monolítico (~3.900 linhas) foi organizado em módulos dedicados (`constants.rs`, `skin.rs`, `arms.rs`, `pose.rs`, `world_fx.rs`, `server.rs` e `lib.rs`), acompanhados de testes unitários automatizados na CI (`cargo test --lib`) e verificação estática de assets (`tools/verify_assets.py`).

### Modelo 3D Articulado, Braços & Animações
- **8 modelos standalone (`models/special/`):** `winchester_body`, `winchester_lever`, `winchester_hammer`, `winchester_trigger`, `winchester_gate`, `winchester_cartridge`, `winchester_casing` e `bullet_hole`, todos gerados deterministicamente a partir do `models/winchester_1873.bbmodel`.
- **Animação mecânica completa:** acionamento do gatilho, queda e re-engatilhamento do cão (`HAMMER_PIVOT_TEX`), ciclo de `+48°` da alavanca (`LEVER_PIVOT_TEX`), janela lateral King's loading gate (`-23°`) recebendo o cartucho `.44-40` em 3D tiro a tiro, e sequência de inspeção na tecla **`I`** (`3.4 s`).
- **Skin real do jogador + braços `slim` (`3px`) / `wide` (`4px`):** decodificação pure-Rust da propriedade Base64 `textures` da Mojang (`UTF-16LE SHA-1`) com mangas externas 3D (`CubeDeformation(0.25)`), fallback determinístico para as 18 skins modernas do Horizon e mão esquerda envolvendo naturalmente o guarda-mão de nogueira (`guarda_mao_traseiro`).
- **Bandoleira diagonal nas costas (`F`):** ao enviar o rifle para a mão secundária (`off-hand`), a arma fica atravessada a `44°` nas costas em 3ª pessoa (`HumanoidPart::Body`), adaptando a profundidade quando o jogador usa peitoral/élitros.
- **Mira limpa em ADS:** oculta automaticamente a mira central (`minecraft:crosshair`) ao alinhar alça e massa de mira.

### Efeitos de Mundo & Áudio CC0
- **Ejeção em 2 estágios de cápsulas `.44-40` em 3D:** a cápsula deflagrada sobe primeiro pela janela superior da culatra (`trava_dorsal`, recortada pelas paredes do receptor) e faz handoff sem salto visual (`0 px`, compensado para qualquer FOV) para a física no mundo, quicando em blocos, lajes e escadas com tilintar metálico antes de repousar na horizontal.
- **Marcas de tiro no terreno (`bullet_hole`):** até `96` decalques cutout iluminados pela luz do mundo (`Block` + `Sky`) aplicados na face exata do impacto com fragmentos do bloco atingido e fumaça, removidos automaticamente se o bloco for quebrado.
- **Fumaça e clarão alinhados à `boca_cano`:** projeção exata da ponta do cano para o espaço do mundo em hipfire, ADS e `F5`.
- **9 áudios `.ogg` CC0 (Domínio Público):** disparo mono `48 kHz`, impacto grave de culatra, alavanca, cão/clique seco, recarga (abertura, inserção por cartucho e fechamento), saque/bandoleira e inspeção, todos com legendas de acessibilidade em `pt_br` e `en_us`.

---

## `v0.8.0` – `v0.8.1` — Dinâmica de 2ª Ordem, Recuo em 2 Camadas e Recarga Contínua
- **Molas de 2ª ordem independentes de FPS (`SecondOrder`):** transição suave de ADS (`FOV 0.67`), escala proporcional de sensibilidade do mouse e corrida tática (`low-ready`).
- **Recuo em 2 camadas:** coice visual com pivô na coronha + subida real da câmera com recuperação suave de `57%` e micro-tremor de disparo.
- **Recarga contínua (`R`):** um único toque em `R` alimenta o magazine tubular (`8` tiros) cartucho por cartucho, com interrupção imediata ao atirar se já houver munição carregada e sem "pulo" de re-equip (`should_cause_reequip_animation`).
- **Balística revisada:** velocidade `15.0 b/t` (`300 m/s`), dispersão real por postura (`0.04` ADS agachado / `0.06` ADS em pé vs. `1.50` no quadril / `2.20` em movimento) e cadência de `120 RPM`.

---

## `v0.5.0` – `v0.7.0` — Base Jogável no Horizon WASM
- Conversão do modelo Blockbench da **Winchester 1873** (`336` elementos, textura `1024×1024`) para o formato estendido do Horizon.
- Registro completo via `.hmod` WebAssembly: rifle, cartucho `.44-40`, projétil (`12.0` de dano), receitas de bancada, aba criativa, barra de munição dourada no ícone, contador HUD e sincronização cliente-servidor.
