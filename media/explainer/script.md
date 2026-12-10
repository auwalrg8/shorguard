# Shorguard explainer: voiceover script (draft for Auwal's approval)

Modelled on the DocumentingBTC reference video (calm female narrator, short plain sentences, lock metaphor).
Target length: about 100–110 s at the reference's pace (about 2.3 words/s, or 137 words/min).
Status: DRAFT. Nothing has been generated.

---

## Voiceover

**[Hook: picking up from the reference]**
In that video, the new design doesn't touch coins in old addresses.
But some of those coins have a problem: their public key may already be visible.

**[Why an exposed public key matters]**
A big enough quantum computer, using Shor's algorithm, could find a private key from its public key.
But it needs to see the public key.

**[Which coins are exposed, and how keys get exposed]**
Some coins show their public key from day one.
The oldest kind, pay-to-public-key, and Taproot.
Others hide it behind a hash.
Spending reveals it.
Use the same address again, and the coins there are exposed.
In November, Glassnode estimated that 35.4 percent of all bitcoin sat in outputs with exposed public keys.
Most of it came from address reuse.

**[What Shorguard is]**
So, which coins are exposed?
That's what Shorguard checks.
It's open source, and it runs offline.
Give it an address, an extended public key or a transaction.
It tells you whether the public key is exposed, and why.

**[How it works, in four steps]**
Here's how it works.
One. It reads what kind of output it is.
Two. It looks for a public key in the output itself.
Three. It checks whether the key was published earlier, like by a past spend.
Four. It writes a report with one of four levels.
When it can't tell, it says undetermined.
It never guesses.

**[What to do]**
If your key is already public, move the coins to a fresh address you've never spent from.
That hides the key again.
It doesn't make them quantum-safe.
No quantum-safe address type is live yet.
When one is, that's where coins can go for good.

**[What it is not]**
Shorguard doesn't move or hold your coins.
It never asks for your private key.

**[Close]**
Find it at github.com/auwalrg8/shorguard.
From the makers of Sabi Wallet.

---

## Sources for every claim

| Claim in the VO | Source |
|---|---|
| "the new design doesn't touch coins in old addresses" | Reference video VO 2:30: "It does not touch coins in old addresses." |
| Shor's algorithm could derive a private key from a public key, and needs the public key | Standard cryptography; wording kept general ("a big enough quantum computer"). The Shorguard README says "Quantum computers cannot break Bitcoin today", so the VO says "could". |
| P2PK writes the public key into the output; P2TR puts a public key on chain; both are EXPOSED_AT_REST | SPEC.md §3.2 table (P2PK "public key, in full"; P2TR "32-byte x-only output key", EXPOSED_AT_REST) |
| Hash-hidden coins (P2PKH, P2WPKH) reveal the key when spent; reuse exposes later coins | SPEC.md §3.3: a confirmed spend "Publishes the key (P2PKH/P2WPKH)… Remaining and later outputs paying that script are EXPOSED_AT_REST." |
| 35.4% / 7.12M BTC, November, Glassnode; mostly address reuse (25.8 points of supply) | Binance Research, "Bitcoin's Resilience and the Post-Quantum Opportunity", 4 Dec 2026: "Glassnode's November estimate put 7.12 million BTC, or 35.4% of issued supply, in outputs with public keys already exposed. Address reuse accounted for 25.8 percentage points". Also Glassnode's LinkedIn post, 10 Nov 2026. The figure is credited to Glassnode. |
| Open source, offline | README: "open-source toolkit", "no network code. It is offline by default", MIT |
| Inputs: address, extended public key, transaction | README Usage: address, descriptor, xpub/ypub/zpub, raw tx hex, files |
| "tells you whether the public key is exposed, and why" | Report has level + reason per output |
| Four levels: exposed at rest, exposed on spend, not exposed, undetermined | SPEC.md §3 |
| Undetermined when it can't tell, never guesses | SPEC.md §3.5 fail-closed; README: "it never assumes EXPOSED_ON_SPEND" |
| Fresh address hides the key again | Glassnode LinkedIn: "Moving those coins to a fresh address ends this exposure." Binance: "A fresh address can reduce the time a public key is exposed." |
| No quantum-safe address type live yet | README "Honest limits": "No post-quantum output type is live on Bitcoin, so there is no 'safe' destination to migrate to yet." |
| Doesn't move or hold coins | SPEC.md §1 out of scope: "Moving funds. Shorguard never builds or signs transactions in phase 1." |
| Never asks for private key or seed | CLI: "Never enter seed words or private keys"; private keys refused |
| Built by the Sabi Wallet project | README: "Built by the Sabi Wallet project." |

## Notes for Auwal
- **Four levels, not two.** The brief suggested green "not exposed" / red "exposed". The tool has four levels, and no deployed output type is NOT_EXPOSED under the draft. The storyboard uses red = exposed at rest, amber = exposed on spend, grey = undetermined, green = not exposed (shown only as "none today").
- **CLI status.** `shorguard check` is built in PR #4 (branch feat/cli-v0.1.0), which is still open. The VO says "checks" and doesn't say "released". Don't show a download link until v0.1.0 is tagged (planned January).
- **Roadmap (not in the VO, to keep it evergreen):** CI Dec 2026 (done), CLI v0.1.0 Jan 2027, WASM in-browser demo Feb 2027, Dart bindings for Sabi Mar 2027 (Sabi ROADMAP.md §2.1). It could be a small end card if you want it.
- **Name.** "Shorguard" is named after Shor. The VO doesn't explain the name; an optional caption could.
