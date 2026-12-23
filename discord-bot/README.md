# Bot de Discord `.boxe` (Ringue 8-Bit)

Base pronta para resolver discussões do seu servidor no ringue:

- `.boxe @usuario` — desafia quem você marcou e manda botões individuais para **P1**, **P2** e **Assistir / Torcer**.
- `.boxe @pessoa1 @pessoa2` — marca duas pessoas para resolverem a treta no jogo.
- `.boxe` — abre uma sala rápida para qualquer um entrar.
- Quando `WS_URL` está configurado apontando para o `ringue-server`, o bot **assiste à luta em silêncio e posta o vencedor automaticamente no canal** quando sair nocaute ou decisão!

## Como rodar
```bash
cd discord-bot
pip install -r requirements.txt
export DISCORD_BOT_TOKEN="SEU_TOKEN"
export GAME_URL="https://p1-install.github.io/ringue-8bit/"
export WS_URL="wss://seu-servidor-ringue"   # opcional ate hospedar o ringue-server
python3 bot.py
```

### Permissões no portal do Discord
Ative **Message Content Intent** em *Bot → Privileged Gateway Intents* para o comando `.boxe` funcionar.

### Subir o servidor multiplayer (`ringue-server`)
Use o `crates/ringue-server/Dockerfile` na sua VPS (atrás de HTTPS/WSS com Caddy ou Nginx) para que todos os jogadores no Discord consigam se conectar pelo navegador sem bloqueio de certificado.
