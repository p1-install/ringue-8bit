# Ringue 8-Bit (Rust + WebAssembly + Multiplayer)

Jogo de boxe arcade em pixel art retrô feito em **Rust**, compilado para **WebAssembly** ultra leve, adaptado para **PC e celular** (retrato e paisagem), com **modo 2P local** e **servidor multiplayer online** estilo *Rei do Ringue* (salas com código, fila automática e espectadores com emotes).

## Estrutura
- `crates/ringue-core` — simulação determinística em Rust puro (zero dependências externas).
- `crates/ringue-wasm` — renderizador pixel art 256×192 em buffer RGBA compilado para WebAssembly.
- `crates/ringue-server` — servidor WebSocket em Rust puro (zero dependências externas) com salas, fila e espectadores.
- `web/` — shell leve para PC/Mobile + suporte PWA + Gamepad API + carregamento automático de áudio **ElevenLabs** e arte **Google Flow**.
- `scripts/gen_elevenlabs.py` — gera locuções e SFX em lote via ElevenLabs.
- `PLAN.md` — plano completo de evolução do jogo.

## Como rodar localmente

### 1. Testar lógica em Rust e compilar WASM
```bash
cargo test -p ringue-core
cargo build --release --target wasm32-unknown-unknown -p ringue-wasm
cp target/wasm32-unknown-unknown/release/ringue_wasm.wasm web/ringue_wasm.wasm
python3 -m http.server 8000 --directory web
```
Abra `http://localhost:8000`.

### 2. Rodar servidor multiplayer online
```bash
cargo run --release -p ringue-server
```
No jogo, clique em **Online**, informe a sala (ex.: `RING`), conecte em `ws://localhost:8080` (ou seu servidor público `wss://...`).

### 3. Gerar áudio com ElevenLabs (opcional)
```bash
ELEVENLABS_API_KEY="sua_chave" python3 scripts/gen_elevenlabs.py
```

### 4. Adicionar arte do Google Flow (opcional)
Siga os prompts em `web/assets/flow/prompts.md` e salve em `web/assets/flow/`.
