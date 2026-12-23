#!/usr/bin/env python3
"""Bot de Discord (.boxe) para o Ringue 8-Bit.

Quando o pessoal estiver discutindo no servidor:
  .boxe @rival            -> desafia @rival e gera links diretos da sala
  .boxe @pessoa1 @pessoa2 -> coloca duas pessoas no ringue (e abre link de plateia)
  .boxe                   -> cria uma sala aberta rapida

Variaveis de ambiente:
  DISCORD_BOT_TOKEN  (obrigatoria)
  GAME_URL           (padrao: https://p1-install.github.io/ringue-8bit/)
  WS_URL             (opcional, ex: wss://boxe.seudominio.com)
"""
import asyncio
import json
import os
import random
import string
from urllib.parse import urlencode

import discord
from discord.ext import commands

GAME_URL = os.environ.get("GAME_URL", "https://p1-install.github.io/ringue-8bit/").strip()
WS_URL = os.environ.get("WS_URL", "").strip()

intents = discord.Intents.default()
intents.message_content = True
bot = commands.Bot(command_prefix=".", intents=intents)


def make_room_code() -> str:
    alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"
    return "".join(random.choice(alphabet) for _ in range(4))


def clean_nick(name: str) -> str:
    return "".join(ch for ch in name if ch.isalnum() or ch in (" ", "_"))[:14].strip() or "BOXEADOR"


def build_link(room: str, role: str, name: str = "", vs: str = "") -> str:
    params = {"mode": "online", "room": room, "role": role}
    if name:
        params["name"] = clean_nick(name)
    if vs:
        params["vs"] = clean_nick(vs)
    if WS_URL:
        params["ws"] = WS_URL
    sep = "&" if "?" in GAME_URL else "?"
    return f"{GAME_URL}{sep}{urlencode(params)}"


async def watch_match_result(channel: discord.abc.Messageable, room: str) -> None:
    """Escuta o ringue-server como espectador e anuncia o vencedor no Discord!"""
    if not WS_URL:
        return
    try:
        import websockets  # type: ignore

        async with websockets.connect(WS_URL, open_timeout=10) as ws:
            await ws.send(json.dumps({"t": "join", "room": room, "name": "BOT_JUIZ", "role": "spec"}))
            deadline = asyncio.get_event_loop().time() + 600  # 10 min max
            while asyncio.get_event_loop().time() < deadline:
                raw = await asyncio.wait_for(ws.recv(), timeout=600)
                if isinstance(raw, str):
                    msg = json.loads(raw)
                    if msg.get("t") == "match_end":
                        embed = discord.Embed(
                            title="🏆 TRETA RESOLVIDA NO RINGUE!",
                            description=(
                                f"**{msg['winner']}** venceu **{msg['loser']}** "
                                f"por **{msg['reason']}** na sala `{room}`!"
                            ),
                            color=0xFFD447,
                        )
                        await channel.send(embed=embed)
                        return
    except Exception:
        return


@bot.event
async def on_ready() -> None:
    print(f"Ringue 8-Bit Bot online como {bot.user} | GAME_URL={GAME_URL}")


@bot.command(name="boxe")
@commands.cooldown(1, 5, commands.BucketType.channel)
async def boxe(ctx: commands.Context, *args: str) -> None:
    """Gera uma sala de boxe para resolver a treta no Ringue 8-Bit."""
    mentions = ctx.message.mentions
    room = make_room_code()

    if len(mentions) >= 2:
        p1, p2 = mentions[0], mentions[1]
    elif len(mentions) == 1:
        p1, p2 = ctx.author, mentions[0]
    else:
        p1, p2 = ctx.author, None

    p1_name = p1.display_name
    p2_name = p2.display_name if p2 else "DESAFIANTE"

    p1_url = build_link(room, "p1", p1_name, p2_name)
    p2_url = build_link(room, "p2", "" if not p2 else p2_name, p1_name)
    spec_url = build_link(room, "spec")

    title = (
        f"🥊 {p1_name} vs {p2_name}!"
        if p2
        else f"🥊 Sala aberta por {p1_name}!"
    )
    desc = (
        f"Chega de discutir no chat. **Resolvam no ringue!**\n\n"
        f"**Sala:** `{room}`\n"
        f"• **{p1_name}:** entra no **Canto Azul (P1)**\n"
        f"• **{p2_name}:** entra no **Canto Vermelho (P2)**\n"
        f"• **Resto do servidor:** pode assistir e torcer em tempo real!"
    )
    if not WS_URL:
        desc += "\n\n*(Aviso: configure `WS_URL` com o servidor Rust público para luta online ao vivo.)*"

    embed = discord.Embed(title=title, description=desc, color=0xFF4F64)
    embed.set_footer(text="Ringue 8-Bit • Rust + WASM • Funciona no PC e no Celular")

    view = discord.ui.View()
    view.add_item(discord.ui.Button(label=f"P1: {clean_nick(p1_name)}", url=p1_url, emoji="🟦"))
    view.add_item(discord.ui.Button(label=f"P2: {clean_nick(p2_name)}", url=p2_url, emoji="🟥"))
    view.add_item(discord.ui.Button(label="Assistir / Torcer", url=spec_url, emoji="👀"))

    ping = f"{p1.mention} {p2.mention}" if p2 else p1.mention
    await ctx.send(content=f"{ping} **Hora de resolver no boxe!**", embed=embed, view=view)

    if WS_URL:
        asyncio.create_task(watch_match_result(ctx.channel, room))


@boxe.error
async def boxe_error(ctx: commands.Context, error: commands.CommandError) -> None:
    if isinstance(error, commands.CommandOnCooldown):
        await ctx.send(f"Calma ai! Espera {error.retry_after:.1f}s antes de abrir outro ringue.")


def main() -> None:
    token = os.environ.get("DISCORD_BOT_TOKEN", "").strip()
    if not token:
        raise SystemExit("Defina DISCORD_BOT_TOKEN antes de rodar o bot.")
    bot.run(token)


if __name__ == "__main__":
    main()
