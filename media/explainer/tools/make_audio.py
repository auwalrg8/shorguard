"""Build the explainer's audio: voice timeline, generated music bed, and the final mix.

Inputs:  audio/voice.json and the vo-*.mp3 files from make_voice.py
Outputs: audio/timeline.json  where each voice section starts on the video timeline (seconds)
         audio/voice.wav      all voice sections placed on the timeline
         audio/music.wav      generated ambient bed, -24 LUFS before ducking, ducked under the voice
         audio/mix.wav        voice + music, normalised to -16 LUFS (the video's soundtrack)

The music is synthesised here from scratch (no samples): soft detuned pads on a slow
four-chord loop, a quiet low pulse, and a little filtered air, through a synthetic reverb.
Nothing in it carries a melody, so it stays out of the way of the narration.

Usage: python tools/make_audio.py
"""
import json
import shutil
import subprocess
from pathlib import Path

import numpy as np
import pyloudnorm as pyln
from scipy import signal
from scipy.io import wavfile
from scipy.ndimage import maximum_filter1d, uniform_filter1d

ROOT = Path(__file__).resolve().parent.parent
AUDIO = ROOT / "audio"
SR = 48_000

# Timeline layout (seconds).
LEAD_IN = 0.6          # silence before the first line
GAP = 0.7              # pause between voice sections
END_HOLD = 3.0         # end card hold after the last line

MUSIC_LUFS = -24.0     # integrated loudness of the bed before ducking
DUCK_DB = 5.0          # how far the bed dips under speech
MIX_LUFS = -16.0       # final soundtrack loudness
PEAK_CEILING = 10 ** (-1.0 / 20)  # -1 dBFS

rng = np.random.default_rng(362)


def ffmpeg():
    exe = shutil.which("ffmpeg") or str(Path.home() / "AppData/Local/Programs/ffmpeg/ffmpeg.exe")
    if not Path(exe).exists() and not shutil.which(exe):
        raise SystemExit("ffmpeg not found")
    return exe


def decode(path):
    """Decode any audio file to mono float32 at SR."""
    raw = subprocess.run(
        [ffmpeg(), "-v", "error", "-i", str(path), "-f", "f32le", "-ac", "1", "-ar", str(SR), "-"],
        capture_output=True, check=True,
    ).stdout
    return np.frombuffer(raw, dtype=np.float32).copy()


# ---- Voice timeline ---------------------------------------------------------------------

def build_voice():
    index = json.loads((AUDIO / "voice.json").read_text(encoding="utf-8"))
    clips, sections, t = [], [], LEAD_IN
    for s in index["sections"]:
        clip = decode(AUDIO / s["file"])
        dur = len(clip) / SR
        sections.append({**s, "start": round(t, 3), "end": round(t + dur, 3), "duration": round(dur, 3)})
        clips.append((t, clip))
        t += dur + GAP
    total = t - GAP + END_HOLD
    voice = np.zeros(int(np.ceil(total * SR)), dtype=np.float32)
    for start, clip in clips:
        i = int(round(start * SR))
        voice[i:i + len(clip)] += clip
    timeline = {
        "fps_note": "times in seconds; the video converts to frames",
        "lead_in": LEAD_IN, "gap": GAP, "end_hold": END_HOLD,
        "total_duration": round(total, 3), "sections": sections,
    }
    (AUDIO / "timeline.json").write_text(json.dumps(timeline, indent=2), encoding="utf-8")
    return voice, total


# ---- Music synthesis --------------------------------------------------------------------

def midi_hz(n):
    return 440.0 * 2 ** ((n - 69) / 12)


BPM = 72
BEAT = 60 / BPM
CHORD_LEN = 8 * BEAT  # two bars per chord
# D minor family, voiced low and open: Dm9, Bbmaj7, Fmaj7(add9), C(add9)/E
CHORDS = [
    [38, 50, 57, 60, 64, 65],
    [34, 50, 57, 58, 62, 65],
    [41, 53, 57, 60, 64, 67],
    [40, 52, 55, 60, 62, 67],
]


def pad_voice(freq, n, t):
    """Several slightly detuned soft oscillators (triangle-ish) with slow drift."""
    out = np.zeros(n)
    for detune in (-7, -2.5, 2.5, 7):  # cents
        f = freq * 2 ** (detune / 1200)
        drift = 1 + 0.0015 * np.sin(2 * np.pi * rng.uniform(0.05, 0.12) * t + rng.uniform(0, 6.28))
        cycles = np.cumsum(f * drift) / SR + rng.uniform(0, 1)  # phase in cycles
        cycles -= np.floor(cycles)
        # Triangle plus a little sine: warm, few high harmonics.
        tri = 1 - 4 * np.abs(cycles - 0.5)
        out += 0.7 * tri + 0.3 * np.sin(2 * np.pi * cycles)
    return out / 4


def adsr(n, attack, release):
    env = np.ones(n)
    a, r = int(attack * SR), int(release * SR)
    env[:a] = np.linspace(0, 1, a) ** 2
    env[n - r:] *= np.linspace(1, 0, r) ** 2
    return env


def lowpass(x, cutoff, order=4):
    sos = signal.butter(order, cutoff, "low", fs=SR, output="sos")
    return signal.sosfiltfilt(sos, x, axis=0)


def synth_reverb_ir(seconds=3.2):
    n = int(seconds * SR)
    t = np.arange(n) / SR
    env = np.exp(-t * 6.9 / seconds)  # -60 dB at the end
    ir = rng.standard_normal((n, 2)) * env[:, None]
    ir = lowpass(ir, 6000, 2)
    ir[: int(0.012 * SR)] = 0  # small pre-delay
    return ir / np.sqrt((ir ** 2).sum(axis=0))


def build_music(total):
    n = int(np.ceil(total * SR))
    t = np.arange(n) / SR
    pads = np.zeros((n, 2))

    # Pads: each chord overlaps the next by a long crossfade.
    # Each of the four chords is rendered once and reused every time it comes round.
    overlap = 2.5
    full = int((CHORD_LEN + overlap) * SR)
    tt = np.arange(full) / SR
    env = adsr(full, 2.2, overlap + 0.5)
    blocks = []
    for notes in CHORDS:
        block = np.zeros((full, 2))
        for k, note in enumerate(notes):
            v = pad_voice(midi_hz(note), full, tt) * env
            gain = 0.55 if k == 0 else 0.32  # root a bit stronger
            pan = 0.5 + 0.35 * np.sin(k * 1.7)  # spread notes across the stereo field
            block[:, 0] += v * gain * np.sqrt(1 - pan)
            block[:, 1] += v * gain * np.sqrt(pan)
        blocks.append(block)
    c, start = 0, 0.0
    while start < total:
        i0 = int(start * SR)
        m = min(full, n - i0)
        if m <= 0:
            break
        pads[i0:i0 + m] += blocks[c % len(blocks)][:m]
        start += CHORD_LEN
        c += 1
    # Slow filter "breathing": blend a dark and a brighter version.
    dark, bright = lowpass(pads, 700), lowpass(pads, 1800)
    breath = 0.5 + 0.5 * np.sin(2 * np.pi * t / (CHORD_LEN * 2) - np.pi / 2)
    pads = dark * (1 - 0.6 * breath[:, None]) + bright * (0.6 * breath[:, None])

    # Low pulse: a soft sine thump on every beat, on the chord root, an octave down.
    pulse = np.zeros(n)
    pulse_len = int(0.55 * SR)
    pt = np.arange(pulse_len) / SR
    beat_i = 0
    while beat_i * BEAT < total:
        bt = beat_i * BEAT
        root = CHORDS[int(bt // CHORD_LEN) % len(CHORDS)][0]
        f = midi_hz(root)
        tone = np.sin(2 * np.pi * f * pt) * np.exp(-pt * 7) * (1 - np.exp(-pt * 400))
        accent = 1.0 if beat_i % 4 == 0 else 0.6
        i0 = int(bt * SR)
        m = min(pulse_len, n - i0)
        pulse[i0:i0 + m] += tone[:m] * accent
        beat_i += 1
    pulse = lowpass(pulse, 300, 2)

    # Air: band-limited noise, very quiet, slowly swelling.
    air = rng.standard_normal((n, 2))
    sos = signal.butter(2, [2500, 7000], "band", fs=SR, output="sos")
    air = signal.sosfiltfilt(sos, air, axis=0) * (0.5 + 0.5 * np.sin(2 * np.pi * t / 23))[:, None]

    # Arrangement: pulse fades in after the hook, sits out for the end card.
    pulse_env = np.clip((t - 8.0) / 6.0, 0, 1) * np.clip((total - 4.5 - t) / 3.0, 0, 1)
    mix = pads * 1.0 + (pulse * pulse_env * 0.55)[:, None] + air * 0.035

    # Reverb, then master fades.
    ir = synth_reverb_ir()
    wet = np.stack([signal.fftconvolve(mix[:, ch], ir[:, ch])[:n] for ch in range(2)], axis=1)
    mix = 0.65 * mix + 0.5 * wet
    fade_in, fade_out = 2.5, 3.5
    master = np.clip(t / fade_in, 0, 1) ** 2 * np.clip((total - t) / fade_out, 0, 1) ** 1.5
    return mix * master[:, None]


# ---- Ducking and loudness ---------------------------------------------------------------

def duck_envelope(voice, n):
    """Gain curve: 1.0 in silence, -DUCK_DB under speech, with soft attack and release."""
    # Work at a 1 kHz control rate: RMS per 1 ms block, then 30 ms windows.
    cr = 1000
    blk = SR // cr
    v = np.pad(voice, (0, max(0, n - len(voice))))[:n]
    m = int(np.ceil(n / blk))
    v = np.pad(v, (0, m * blk - n)).reshape(m, blk)
    power = uniform_filter1d((v ** 2).mean(axis=1), size=30)
    speech = (power > 10 ** (-45 / 10)).astype(float)  # RMS above -45 dBFS
    # Hold across the short gaps between words so the bed doesn't pump.
    speech = maximum_filter1d(speech, size=350)
    target = np.where(speech > 0, 10 ** (-DUCK_DB / 20), 1.0)
    # One-pole smoothing: faster down (attack) than up (release).
    a_att, a_rel = np.exp(-1 / (0.12 * cr)), np.exp(-1 / (0.6 * cr))
    g = np.empty(m)
    cur = 1.0
    for i in range(m):
        a = a_att if target[i] < cur else a_rel
        cur = a * cur + (1 - a) * target[i]
        g[i] = cur
    return np.interp(np.arange(n) / SR, (np.arange(m) + 0.5) / cr, g)


def loudness(x):
    return pyln.Meter(SR).integrated_loudness(x)


def normalise(x, lufs):
    return x * 10 ** ((lufs - loudness(x)) / 20)


def write(path, x):
    wavfile.write(path, SR, np.clip(x, -1, 1).astype(np.float32))


def main():
    voice, total = build_voice()
    n = len(voice)
    music = build_music(total)[:n]
    music = normalise(music, MUSIC_LUFS)
    bed_lufs = loudness(music)
    music *= duck_envelope(voice, n)[:, None]

    voice_st = np.stack([voice, voice], axis=1).astype(np.float64)
    mix = voice_st + music
    gain = 10 ** ((MIX_LUFS - loudness(mix)) / 20)
    gain = min(gain, PEAK_CEILING / np.abs(mix).max())  # keep true-ish peaks under -1 dBFS
    mix *= gain

    write(AUDIO / "voice.wav", voice_st)
    write(AUDIO / "music.wav", music)
    write(AUDIO / "mix.wav", mix)
    print(f"timeline: {total:.2f}s")
    print(f"music bed: {bed_lufs:.1f} LUFS before ducking, {loudness(music):.1f} LUFS after")
    print(f"voice: {loudness(voice_st):.1f} LUFS   mix: {loudness(mix):.1f} LUFS, "
          f"peak {20 * np.log10(np.abs(mix).max()):.1f} dBFS (mix gain {20 * np.log10(gain):+.1f} dB)")


if __name__ == "__main__":
    main()
