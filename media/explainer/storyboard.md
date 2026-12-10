# Shorguard explainer: storyboard and production plan (draft for Auwal's approval)

Format: portrait 1080×1920, 60 fps like the reference, about 2:00 total.
Timings assume the reference's pace (about 2.3 words/s). They will shift once a real voice track exists.
Status: DRAFT. Nothing has been generated.

## Visual language (from the reference)
- Dark, near-black background with faint repeated lock outlines. Orange (#F7931A-ish) line art and white text.
- Full-orange title cards for section turns ("SHRINCS", "HERE IS HOW IT WORKS." in the reference).
- Burned-in captions at the bottom, with key words in orange.
- Line-art padlocks, keys, trees and laptops. Slow, steady motion: draw-on lines, gentle slides, no fast cuts.

## Shorguard's own visuals
- **Exposed key:** a padlock with a key taped to its side (visible to anyone). **Hidden key:** a padlock with a hash grid ("#") covering the keyhole.
- **Scanner / shield:** an orange line-art shield with a scanning line that sweeps over address cards.
- **Result cards:** red = EXPOSED AT REST, amber = EXPOSED ON SPEND, grey = UNDETERMINED, green = NOT EXPOSED. The green card only appears in the four-level list with the note "(none today)", because the draft says no deployed output type qualifies.

## Storyboard

| # | Time | VO line | On-screen visual | Caption words to highlight (orange) | Motion |
|---|---|---|---|---|---|
| 1 | 0:00–0:05 | In that video, the new design doesn't touch coins in old addresses. | Callback to the reference: a stack of locks (SHRINCS #, P-521, original curve) on the right, a row of old padlocks labelled "OLD ADDRESSES" on the left, left alone. | **new design** / **old addresses** | Old locks fade in, slightly dimmed. The stack stays still. |
| 2 | 0:05–0:12 | But some of those coins have a problem: their public key may already be visible. | One old padlock gets a **key taped to its side**. | **public key** / **visible** | The tape draws on; the key pulses once. |
| 3 | 0:12–0:19 | A big enough quantum computer, using Shor's algorithm, could find a private key from its public key. | A line-art quantum chip (grid of qubits) emits a beam toward the taped key. Label "SHOR'S ALGORITHM". | **quantum computer** / **Shor's algorithm** | Beam sweeps; the taped key glows. |
| 4 | 0:19–0:23 | But it needs to see the public key. | The beam stops at a hash-covered padlock (keyhole hidden by a "#" grid). | **needs to see** / **public key** | Beam fades against the grid. |
| 5 | 0:23–0:28 | Some coins show their public key from day one. | Two padlocks with keys taped on slide in. | **from day one** | Slide in from the bottom. |
| 6 | 0:28–0:33 | The oldest kind, pay-to-public-key, and Taproot. | Labels appear under them: "P2PK" and "TAPROOT (P2TR)". | **pay-to-public-key** / **Taproot** | Labels type on. |
| 7 | 0:33–0:37 | Others hide it behind a hash. | A third padlock: keyhole covered by the hash grid, labelled "P2PKH / P2WPKH". | **hide** / **hash** | Grid wipes over the keyhole. |
| 8 | 0:37–0:41 | Spending reveals it. | An arrow "SPEND" pulls the grid away and the key appears. | **Spending** / **reveals** | Grid slides off. |
| 9 | 0:41–0:45 | Use the same address again, and the coins there are exposed. | More coins (orange circles) flow into the same now-revealed lock. | **same address** / **exposed** | Coins drop in one by one. |
| 10 | 0:45–0:53 | In November, Glassnode estimated that 35.4 percent of all bitcoin sat in outputs with exposed public keys. | **Orange title card:** big "35.4%" over a supply bar; small source line "Glassnode, Nov 2026, via Binance Research". | **35.4 percent** | Number counts up from 0 to 35.4. |
| 11 | 0:53–0:57 | Most of it came from address reuse. | The exposed slice splits; the larger part labelled "ADDRESS REUSE". | **address reuse** | Slice separates. |
| 12 | 0:57–1:00 | So, which coins are exposed? | Question mark above a row of mixed locks. | **which coins** | Question mark draws on. |
| 13 | 1:00–1:05 | That's what Shorguard checks. It's open source, and it runs offline. | **Orange title card:** "SHORGUARD". Small badges "OPEN SOURCE" and "OFFLINE". | **Shorguard** / **open source** / **offline** | Logo/wordmark scales in; badges pop. |
| 14 | 1:05–1:11 | Give it an address, an extended public key or a transaction. | Three input cards: "ADDRESS", "XPUB", "TRANSACTION" flow into a terminal window: `shorguard check …` | **address** / **extended public key** / **transaction** | Cards slide into the terminal. |
| 15 | 1:11–1:16 | It tells you whether the public key is exposed, and why. | Terminal prints a report block: `level: EXPOSED_AT_REST` + `reason: structural_public_key…` (styled like the real CLI output). | **exposed** / **why** | Text prints line by line. |
| 16 | 1:16–1:19 | Here's how it works. | Orange title card "HERE IS HOW IT WORKS." (same as the reference). | **HOW IT WORKS** | Cut. |
| 17 | 1:19–1:23 | One. It reads what kind of output it is. | Step "1": scanner sweeps an address card; tag appears: "P2TR". | **One** / **kind of output** | Scan line moves down. |
| 18 | 1:23–1:27 | Two. It looks for a public key in the output itself. | Step "2": magnifier finds a key drawn inside the output box. | **Two** / **public key** | Magnifier zooms. |
| 19 | 1:27–1:33 | Three. It checks whether the key was published earlier, like by a past spend. | Step "3": a chain of blocks scrolls by; one block lights up with a key. | **Three** / **published earlier** | Blocks scroll left. |
| 20 | 1:33–1:39 | Four. It writes a report with one of four levels. | Step "4": four result cards stack: red EXPOSED AT REST, amber EXPOSED ON SPEND, green NOT EXPOSED "(none today)", grey UNDETERMINED. | **Four** / **four levels** | Cards fan out. |
| 21 | 1:39–1:44 | When it can't tell, it says undetermined. It never guesses. | The grey UNDETERMINED card moves to the centre; a small shield ticks. | **undetermined** / **never guesses** | Grey card slides forward. |
| 22 | 1:44–1:50 | If your key is already public, move the coins to a fresh address you've never spent from. | Coins move from a lock with a taped key into a new lock with a hash-covered keyhole, labelled "FRESH". | **fresh address** / **never spent** | Coins arc across. |
| 23 | 1:50–1:54 | That hides the key again. | Close-up: the fresh lock's hash grid closes over the keyhole. | **hides the key** | Grid closes. |
| 24 | 1:54–2:00 | It doesn't make them quantum-safe. No quantum-safe address type is live yet. When one is, that's where coins can go for good. | A dotted outline of a future lock labelled "QUANTUM-SAFE (NOT LIVE YET)" next to the fresh lock; a dotted arrow toward it. | **not** / **quantum-safe** / **not live yet** | Dotted outline pulses softly. |
| 25 | 2:00–2:04 | Shorguard doesn't move or hold your coins. It never asks for your private key. | Three crossed-out icons: a hand moving a coin, a vault, a key labelled "PRIVATE KEY". | **doesn't move** / **hold** / **private key** | Crosses draw on. |
| 26 | 2:04–2:08 | Find it at github.com/auwalrg8/shorguard. From the makers of Sabi Wallet. | **Orange end card:** "SHORGUARD", github.com/auwalrg8/shorguard, "from the makers of Sabi Wallet" + Sabi logo (if provided). | **Shorguard** / **Sabi Wallet** | Slow fade in; hold 2 s. |

Estimated total: about 2:08 including the end-card hold. If the pace needs to be 2:00 or less, scenes 24–25 can be tightened.

---

## Production plan

### Which scenes suit which method
- **Motion graphics (HTML/SVG or Remotion, rendered with ffmpeg): all 26 scenes.** The reference itself is flat 2D line art with captions, so code-drawn animation matches it best, keeps text and addresses exact, and costs nothing.
- **AI video generator:** only useful for optional atmospheric inserts (for example a glowing quantum chip in scene 3, or a slow push-in on a padlock). AI video tends to garble text, labels and addresses, and it won't hold a consistent flat line-art style. **Recommended AI clip count: 0.** If Auwal wants texture, at most **2 clips × 5 s = 10 s**, used as background layers under motion-graphic overlays.

### Voice
- Calm female narrator, like the reference. Short sentences with small pauses.
- Options: ElevenLabs (best quality; Starter $6/mo, $1 first month), free edge-tts neural voices (for example en-US-JennyNeural / AriaNeural; check its terms before commercial use), or a local open-source TTS such as Kokoro.

### Music
- A quiet, steady electronic bed like the reference, ducked under the voice. Use royalty-free music with a clear licence, or generate it (ElevenLabs Music is on its plans). No music is needed until the voice and cut are locked.

### Cost and effort per approach (estimates)

| Approach | Cash cost | Effort | Fit with the reference |
|---|---|---|---|
| **A. Code-drawn motion graphics (Remotion or HTML/SVG + ffmpeg) on the bot's box or Auwal's PC, plus free TTS** | **$0** | About 1–2 days of bot/Claude Code time for 26 scenes, plus review rounds | Best: flat line art, exact text |
| B. Same visuals + ElevenLabs Starter voice | $1–6 | Same as A | Best voice match |
| C. CapCut or Canva manual assembly by Auwal | $0 (free tiers) to about $18–20/mo (Pro) | Several hours of Auwal's own time | Good, but manual |
| D. Hybrid: A + 1–2 AI background clips from local ComfyUI/Wan 2.1 | $0 | +0.5 day | Optional texture |
| E. Mostly AI video (paid tool) | One month of a plan (about $7–30) | Many retries to keep style consistent | Weak for text-heavy explainers |

**Recommendation:** Approach A, with B if Auwal wants the ElevenLabs voice. Build the scenes as SVG/HTML or Remotion, render with ffmpeg, and use free edge-tts or ElevenLabs. Use 0 AI video clips.

### AI video clip count (for cost estimation)
- Recommended: **0 clips, 0 s.**
- Optional texture: **2 clips, 10 s total** (scenes 3 and 22 backgrounds), which fits in free daily Flow credits or local Wan 2.1.
- If the whole video were AI-generated: 26 scenes × about 5 s = **about 130 s of generated footage**, and with 2–3 retries per shot, **about 50–80 generations**. This isn't recommended.

---

## (a) What Auwal needs to provide or decide
1. **Approve or edit the script** (script.md), including whether to keep the 35.4% figure and its on-screen source credit "Glassnode, Nov 2026, via Binance Research".
2. **Voice:** which voice (ElevenLabs, free edge-tts, local TTS, or his own recording), and accent preference.
3. **Brand assets:** a Shorguard logo or wordmark if one exists (the repo has none; the storyboard uses a text wordmark), the Sabi Wallet logo for the end card, brand colours and fonts if set.
4. **Result-card colours:** OK to use red / amber / grey / green for the four levels?
5. **Roadmap on the end card?** Optional small line: "CLI Jan · browser demo Feb · Sabi integration Mar". Default: leave it out.
6. **Music:** yes/no, and whether to use a royalty-free track or generated music.
7. **Accounts:** only if he wants paid tools (ElevenLabs, Kling, and so on). None needed for approach A.
8. **Where to publish:** @SabiWallet, @auwalrg, or both. Nothing gets posted without his OK.
9. **CLI status:** PR #4 is open, not merged. OK to say "checks" without calling it released.

## (b) Outside tools he could use himself (prices checked on the web, 10 Dec 2026; US list prices before tax)

| Tool | Type | Price | Fit for this video |
|---|---|---|---|
| **Remotion** | Motion graphics in code, rendered with ffmpeg | Free for individuals and companies up to 3 people | **Best fit:** exact text, consistent line art, $0 |
| HTML/SVG + ffmpeg | Motion graphics | Free | Same as Remotion, simpler |
| **Local ComfyUI + Wan 2.1** (RTX 5080 laptop, 16 GB) | AI video | Free (Apache 2.0 model) | Only for optional background texture; AI won't render text or labels reliably |
| Kling | AI video | Free Basic (no monthly credits, watermark); Standard $6.99 first month, then $8.80/mo (660 credits) | Good quality, but poor fit for flat explainers |
| Runway | AI video | Free (125 credits once); Standard $15/mo ($12/mo yearly, 625 credits); Gen-4.5 = 12 credits/s | Same: cinematic, not line-art explainer |
| Google Flow (Veo 3.1 Lite) | AI video | 50 free credits/day; AI Plus $4.99/mo (200 credits); AI Pro $19.99/mo (1,000 credits); Veo 3.1 Lite 4/6/8 s clip = 10 credits | Free daily credits could cover 2 optional clips |
| Hailuo / MiniMax | AI video | Free one-time trial (watermark); Standard $14.99/mo list (1,000 credits), often discounted | Same limitation |
| Pika | AI video | Free (no monthly credits, no commercial licence); Starter $10/mo (600 credits) | Same limitation |
| Luma Dream Machine | AI video | Plus $30/mo (10,000 credits); 5 s 720p = 100 credits | Pricier; same limitation |
| OpenAI Sora | AI video | **Not available:** sora.chatgpt.com says "Sora is no longer available"; the app shut down 26 Apr 2026 | Not an option |
| **ElevenLabs** | Voice | Free (10k credits, no commercial licence); Starter $1 first month, then $6/mo (30k credits, commercial licence) | Best calm-narrator quality |
| edge-tts (Microsoft neural voices) | Voice | Free | Good free fallback; check terms for commercial use |
| CapCut | Editing | Pro shown at $19.99/mo; free tier available | Fine for assembling clips and captions by hand |
| Canva | Editing / design | Pro $18/mo or $144/yr; free tier available | Fine for end cards and captions by hand |

**Cheapest good route:** code-drawn motion graphics (Remotion or HTML/SVG + ffmpeg) for all scenes, with a free TTS voice (edge-tts or local), for **$0**. If he wants a better voice, add ElevenLabs Starter at **$1 for the first month**. No paid AI video tool is needed.

Sources: Kling (evonsoft / aisoftwarecomparison, checked Oct–Nov 2026), Runway pricing page, Google Flow help and gemini.google subscriptions, Hailuo (aiplanly, checked 5 Dec 2026), Pika pricing, Luma pricing, sora.chatgpt.com, ElevenLabs pricing page, CapCut pricing page, Canva pricing, Remotion license page.
