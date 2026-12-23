# Ringue 8-Bit: Plano Completo (Rust + WASM + Multiplayer + Mobile/PC)

## 1. Visão do Jogo
**Ringue 8-Bit** é um jogo de boxe arcade em pixel art retrô inspirado em clássicos de ringue (visão por cima do ombro), construído em **Rust compilado para WebAssembly** para carregar instantaneamente no celular e no PC com peso mínimo.

### Pilares
- **Leveza extrema**: núcleo lógico e renderizador em Rust/WASM (`opt-level = "z"`, LTO), sem frameworks pesados.
- **Leitura imediata**: cada golpe rival tem sinal visual (`!`), som próprio e janela justa de esquiva.
- **Ritmo de recompensa**: esquivar enche fôlego e abre janela de combo; contra-atacar gera estrelas (**★**) para o **Gancho Especial**.
- **Social e competitivo**: partidas rápidas **1v1**, fila **Rei do Ringue** (vários jogadores na mesma sala, quem ganha fica no ringue) e **espectadores com torcida/emotes**.

---

## 2. Modos de Jogo
| Modo | Jogadores | Descrição |
| :--- | :--- | :--- |
| **Campeonato** | 1 jogador | Suba do Circuito Amador ao Mundial enfrentando 6 rivais únicos. |
| **Local (Versus)** | 2 no mesmo PC | Duelo lado a lado no mesmo teclado (P1: WASD/JK vs P2: Setas/1-2). |
| **Sala Online 1v1** | 2+ (até 16 na sala) | Código de 4 letras. Dois lutam, os demais assistem, torcem e entram na fila **Rei do Ringue**. |
| **Torneio (Fase 2)** | 4 ou 8 jogadores | Chaveamento mata-mata automático dentro da sala com placar ao vivo. |
| **Treino / Saco (Fase 2)** | 1 jogador | Cronômetro livre com indicador visual da janela exata de esquiva e contra-ataque. |

---

## 3. Elenco (6 Boxeadores / 2 Circuitos)

### Circuito Amador
1. **João "Pedrada"** (`4-1-0`): ritmo cadenciado, jabs retos e ganchos abertos. Ideal para aprender esquiva.
2. **Bruna "Raio"** (`11-0-0`): rápida, combina sequências duplas esquerda/direita e fintas curtas.
3. **Beto "Muralha"** (`15-2-0`, *planejado*): guarda fechada; exige golpes no corpo ou contra-ataque no `!` para quebrar a defesa.

### Circuito Mundial
4. **Kira "Sombra"** (`19-1-0`, *planejado*): muda de base e mistura finta rápida antes do cruzado.
5. **Titã "Martelo"** (`24-0-0`): campeão pesado com uppercut devastador e alto HP.
6. **Lenda "Ciclone"** (`32-0-0`, *chefe secreto*): mistura todos os padrões com ritmo crescente no Round 3.

*(A primeira entrega em Rust já traz **Pedrada**, **Raio** e **Martelo** jogáveis e prontos para expandir para os 6 com os mesmos dados em `crates/ringue-core/src/roster.rs`.)*

---

## 4. Profundidade de Combate
- **Esquiva (Esq/Dir)**: evita golpes retos/do lado certo e devolve **+18 de fôlego**.
- **Esquiva Perfeita (Fase 2)**: desviar nos últimos 150ms ativa câmera lenta rápida e +50% de dano no próximo golpe.
- **Defesa / Bloqueio**: segura dano de jabs/ganchos, mas drena fôlego e sofre dano residual contra *uppercuts*.
- **Contra-ataque (`CONTRA!`)**: acertar o rival durante o flash amarelo **`!`** cancela o golpe dele e concede **+1 ★**.
- **Gancho Especial (`★`)**: consome 1 estrela para um golpe imparável com tremor, sparks e recuo pesado.
- **Fôlego / Exaustão**: zerar o fôlego deixa o lutador sem atacar por 1,6s (só pode esquivar para recuperar).
- **Quedas e TKO**: 3 quedas no mesmo round (ou 3 totais no Arcade) dão **Nocaute Técnico**. No knockdown, aperte rápido para levantar antes do 10.
- **Torcida Online**: espectadores enviam reações (`👏`, `🔥`, `😱`) que aparecem no ringue e animam a plateia.

---

## 5. Adaptação Mobile e PC
- **PC**:
  - Teclado completo (`A/D` ou `←/→` esquiva, `S/↓` defesa, `J/K` ou `Z/X` socos, `Espaço`/`Enter`/`W`/`↑` especial, `P` pausa, `M` mudo).
  - Suporte nativo à **Gamepad API** (controles Xbox/PlayStation/genéricos).
  - Layout widescreen limpo centralizado.
- **Mobile (Retrato e Paisagem)**:
  - **Modo Retrato**: ringue no topo, controles largos e ergonômicos divididos para os polegares logo abaixo.
  - **Modo Paisagem**: controles flanqueiam o ringue em estilo videogame portátil.
  - **Gestos de toque direto no ringue**: deslizar para esquerda/direita esquiva, deslizar para baixo defende, tocar esquerda/direita soca, tocar no centro solta o especial.
  - **Vibração háptica (`navigator.vibrate`)** opcional em golpes fortes e quedas.
  - **PWA (`manifest.webmanifest`)**: permite instalar na tela inicial sem barra do navegador.

---

## 6. Arquitetura Técnica em Rust (Extremamente Leve)
```text
ringue-8bit/
├── Cargo.toml                     # Workspace Rust
├── crates/
│   ├── ringue-core/               # Simulação determinística compartilhada (zero I/O)
│   │   └── src/
│   │       ├── lib.rs             # Estados, combate, IA, protocolo de sala
│   │       └── roster.rs          # Dados dos rivais e arenas
│   ├── ringue-wasm/               # Cliente WebAssembly leve (~30-80 KB)
│   │   └── src/
│   │       ├── lib.rs             # Exportações C/JS mínimas (init, tick, input, render)
│   │       ├── render.rs          # Pixel art 256×192 no buffer RGBA (sem libs pesadas!)
│   │       └── font.rs            # Fonte bitmap própria 4×5 em Rust
│   └── ringue-server/             # Servidor multiplayer WebSocket em Rust (std/leve)
│       └── src/
│           └── main.rs            # Salas com código, 1v1, fila Rei do Ringue, espectadores
├── web/
│   ├── index.html                 # Shell leve PC/Mobile + Web Audio + WebSocket + Gamepad
│   ├── manifest.webmanifest       # Suporte PWA mobile
│   ├── app.js                     # Cola fina JS <-> WASM (áudio, toque, WS, assets opcionais)
│   └── assets/
│       ├── audio/                 # Manifest + MP3 gerados via ElevenLabs (fallback 8-bit)
│       └── flow/                  # Prompts + WebP/MP4 gerados via Google Flow (fallback pixel art)
├── scripts/
│   └── gen_elevenlabs.py          # Gera locuções e SFX em lote com ELEVENLABS_API_KEY
└── .github/workflows/deploy.yml   # Build Rust→WASM + deploy automático no GitHub Pages
```

### Por que esse formato é tão leve?
- Em vez de carregar `wasm-bindgen`, `bevy` ou `macroquad` (que passam de 1-5 MB), o **`ringue-wasm`** escreve os pixels `256×192` direto num buffer RGBA compartilhado em memória Linear WASM e o JS só faz `putImageData` numa tela escalada com `image-rendering: pixelated`.
- Resultado: binário WASM na casa de **dezenas de KB**, partida instantânea até em 3G/4G fraco!
- A mesma lógica em **`ringue-core`** roda tanto no navegador quanto no servidor multiplayer.

---

## 7. Pipeline ElevenLabs (Áudio e Locução)
- Lista pronta em `web/assets/audio/manifest.json`.
- Script `scripts/gen_elevenlabs.py` lê `ELEVENLABS_API_KEY` do ambiente e salva os MP3 otimizados em `web/assets/audio/`.
- O jogo toca automaticamente os arquivos do ElevenLabs quando disponíveis e usa o sintetizador 8-bit embutido como reserva instantânea.

### Falas e Efeitos Prioritários
1. Locutor: `round_1`, `round_2`, `round_3`, `fight` ("Lute!"), `counter` ("Contra-ataque!"), `knockdown` ("Queda!"), `knockout` ("Nocaute!"), `tko` ("Nocaute técnico!"), `you_win`, `champion`, `game_over`.
2. Apresentações dos rivais: `intro_pedrada`, `intro_raio`, `intro_martelo`.
3. Efeitos sonoros reais/estilizados: `bell`, `punch_light`, `punch_heavy`, `block`, `crowd_cheer`.

---

## 8. Pipeline Google Flow (Arte e Animação)
Prompts prontos em `web/assets/flow/prompts.md`:
- Fundos panorâmicos de arenas (Ginásio do Bairro, Arena Neon Elétrica, Estádio Mundial).
- Retratos estilizados dos lutadores para a tela de entrada (`INTRO`).
- Vinhetas curtas de entrada no ringue e cinturão de campeão (para tela de título / marketing).
- O shell web detecta automaticamente arquivos WebP em `web/assets/flow/` e faz composição com o canvas pixel art sem quebrar o jogo offline.

---

## 9. Roadmap de Evolução
- **Fase 1 (esta entrega)**: Workspace Rust completo, cliente WASM ultra-leve, servidor WebSocket multiplayer com salas/fila/espectadores, UI adaptativa Mobile + PC + Gamepad, kit ElevenLabs/Flow, GitHub Actions + deploy no GitHub Pages.
- **Fase 2**: Hospedar `ringue-server` em servidor público com WSS (HTTPS) para partidas pela internet (ex.: VPS própria / Fly.io / Railway).
- **Fase 3**: Gerar todos os áudios com ElevenLabs e artes/vinhetas com Google Flow.
- **Fase 4**: 3 rivais extras, modo Torneio 4/8 jogadores, esquiva perfeita, ranking global e rollback netcode.
