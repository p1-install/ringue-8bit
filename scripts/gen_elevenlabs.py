#!/usr/bin/env python3
"""Gera locucoes (TTS) e efeitos sonoros (SFX) do Ringue 8-Bit via ElevenLabs.

Uso:
  ELEVENLABS_API_KEY="sua_chave" python3 scripts/gen_elevenlabs.py
"""
import json
import os
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AUDIO_DIR = ROOT / "web" / "assets" / "audio"
MANIFEST = AUDIO_DIR / "manifest.json"


def post_json(url: str, key: str, payload: dict) -> bytes:
    req = urllib.request.Request(
        url,
        data=json.dumps(payload).encode("utf-8"),
        headers={
            "xi-api-key": key,
            "Content-Type": "application/json",
            "Accept": "audio/mpeg",
        },
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=60) as resp:
        return resp.read()


def main() -> int:
    key = os.environ.get("ELEVENLABS_API_KEY", "").strip()
    if not key:
        print("Defina ELEVENLABS_API_KEY antes de executar.", file=sys.stderr)
        return 1

    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    voice_id = manifest["voice_id"]
    model_id = manifest["model_id"]
    AUDIO_DIR.mkdir(parents=True, exist_ok=True)

    for item in manifest.get("lines", []):
        out = AUDIO_DIR / f"{item['id']}.mp3"
        print(f"[TTS] {item['id']} -> {out.name}")
        data = post_json(
            f"https://api.elevenlabs.io/v1/text-to-speech/{voice_id}",
            key,
            {
                "text": item["text"],
                "model_id": model_id,
                "voice_settings": {
                    "stability": 0.42,
                    "similarity_boost": 0.80,
                    "style": 0.55,
                    "use_speaker_boost": True,
                },
            },
        )
        out.write_bytes(data)

    for item in manifest.get("sfx", []):
        out = AUDIO_DIR / f"{item['id']}.mp3"
        print(f"[SFX] {item['id']} -> {out.name}")
        data = post_json(
            "https://api.elevenlabs.io/v1/sound-generation",
            key,
            {
                "text": item["prompt"],
                "duration_seconds": item.get("duration_seconds", 1.2),
                "prompt_influence": 0.5,
            },
        )
        out.write_bytes(data)

    cfg_path = ROOT / "web" / "assets" / "config.json"
    cfg = json.loads(cfg_path.read_text(encoding="utf-8")) if cfg_path.exists() else {}
    cfg["elevenlabsAudio"] = True
    cfg_path.write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")
    print("Concluido! Todos os arquivos foram salvos em web/assets/audio/ e ativados em config.json.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
