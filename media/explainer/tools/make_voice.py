"""Generate the Shorguard explainer voiceover with edge-tts.

Reads the approved voiceover from ../script.md (the text between "## Voiceover" and the next
"---"), split into sections by the **[Section title]** markers. For each section it writes
  audio/vo-NN-<slug>.mp3     the narration
  audio/vo-NN-<slug>.json    word-level timings (WordBoundary events), in seconds
and audio/voice.json, an index of all sections with their durations.

Usage: python tools/make_voice.py [--voice en-NG-EzinneNeural] [--rate -5%]
"""
import argparse
import asyncio
import json
import re
import shutil
import subprocess
from pathlib import Path

import edge_tts

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "script.md"
OUT = ROOT / "audio"
TICKS = 10_000_000  # edge-tts offsets are in 100 ns units


def read_sections():
    text = SCRIPT.read_text(encoding="utf-8")
    body = text.split("## Voiceover", 1)[1].split("\n---", 1)[0]
    sections = []
    for m in re.finditer(r"\*\*\[(.+?)\]\*\*\s*\n(.*?)(?=\n\*\*\[|\Z)", body, re.S):
        title = m.group(1).strip()
        lines = [ln.strip() for ln in m.group(2).strip().splitlines() if ln.strip()]
        sections.append({"title": title, "lines": lines})
    if not sections:
        raise SystemExit("No voiceover sections found in script.md")
    return sections


def slug(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")[:40]


def ffprobe_duration(path):
    ffprobe = shutil.which("ffprobe")
    if not ffprobe:
        return None
    out = subprocess.run(
        [ffprobe, "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(path)],
        capture_output=True, text=True, check=True,
    )
    return float(out.stdout.strip())


async def synth(text, voice, rate, mp3_path):
    comm = edge_tts.Communicate(text, voice, rate=rate, boundary="WordBoundary")
    words = []
    with open(mp3_path, "wb") as f:
        async for chunk in comm.stream():
            if chunk["type"] == "audio":
                f.write(chunk["data"])
            elif chunk["type"] == "WordBoundary":
                words.append({
                    "text": chunk["text"],
                    "start": round(chunk["offset"] / TICKS, 3),
                    "end": round((chunk["offset"] + chunk["duration"]) / TICKS, 3),
                })
    return words


async def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--voice", default="en-NG-EzinneNeural")
    ap.add_argument("--rate", default="-5%")
    args = ap.parse_args()

    OUT.mkdir(exist_ok=True)
    index = {"voice": args.voice, "rate": args.rate, "sections": []}
    for i, sec in enumerate(read_sections(), 1):
        name = f"vo-{i:02d}-{slug(sec['title'])}"
        mp3 = OUT / f"{name}.mp3"
        # Lines are joined with a space; each line ends in punctuation, so the voice pauses.
        text = " ".join(sec["lines"])
        words = await synth(text, args.voice, args.rate, mp3)
        duration = ffprobe_duration(mp3) or (words[-1]["end"] if words else 0)
        data = {
            "section": i, "title": sec["title"], "file": mp3.name, "text": text,
            "lines": sec["lines"], "duration": round(duration, 3), "words": words,
        }
        (OUT / f"{name}.json").write_text(json.dumps(data, indent=2), encoding="utf-8")
        index["sections"].append({k: data[k] for k in ("section", "title", "file", "duration")}
                                 | {"timings": f"{name}.json"})
        print(f"{name}: {duration:6.2f}s, {len(words)} words")
    total = sum(s["duration"] for s in index["sections"])
    index["total_duration"] = round(total, 3)
    (OUT / "voice.json").write_text(json.dumps(index, indent=2), encoding="utf-8")
    print(f"total: {total:.2f}s")


if __name__ == "__main__":
    asyncio.run(main())
