# Pixie — local AI assistant

**Role:** Local AI familiar with tools (files, shell, house spells), fully offline. `pixie` / `pixie "…"`; llama-server on `127.0.0.1:8080` via `menagerie`.

**Status:** Rust engine (v0.3.24). Python `bin/pixie` retired. Menagerie / ask / imp stay Python in this pass.

## Current

- **Slash commands** (v0.3.22): typing `/` in the prompt opens a floating command menu above the prompt box — live-filtered as you type, Up/Down to select, Tab completes (arg commands leave a trailing space), Enter executes exact commands or completes. `/help`, `/model [name]` (Menagerie mouth-hop), `/rune <chat|deep|build|plan>`, `/sudo`, `/voice [on|off]`, `/compact`, `/sparkle`, `/verbose`, `/new`. Unknown commands stay local (never sent to the model). `/model`, `/rune`, `/new` refused in contact sessions.
- **v0.3.23 additions:** `/undo` reverts the last file write/edit (journal of local file tools; bash writes are not undoable). `/wish` paints an image through the chat `generate_image` path — everything after the command is the prompt. `/model <filter>` opens a popup of matching chat models — filter as you type, Up/Down, Tab completes, Enter selects and hops the mouth; bare `/model` still cycles.
- **v0.3.24 additions:** title bar shows `~{used}/{ceiling} tok` beside the context meter. `/plan [view|drop|build]` views, drops, or approves the session plan (Build works the plan step by step). `/image [name]` picks the image generator for `/wish`/`generate_image` from menagerie's `kind: image` models. `/auto [model]` picks the Auto away-reply model instead of the default. All three share the `/model` popup picker; no-arg forms cycle.
- **Qwen-Image 2.1 Turbo** (v0.3.26) paints via `--diffusion-model` + Qwen3-VL text encoder (`--llm`) + separate VAE, 8 steps at CFG 1 with the checkpoint's sigma schedule and `--diffusion-fa`. Companion weights live on the model's menagerie entry as `llm`/`vae` keys. Verified ~158 s per 1024² on the house GPU through the normal hop. Text encoders and `mmproj` files stay out of the `/model` and `/image` lists.

## Current

- Engine: Rust ELF `~/.local/lib/faeos/pixie`, thin launcher `~/bin/pixie`. Build: `./build.sh install --house`.
- Model: Huihui Qwen3-8B abliterated v2 Q4_K_M on this box (menagerie). Live mouth is GPU (`-ngl 99`), ctx **16384**. Native GGUF window is 40k.
- Bare `pixie` holds the house-star splash until `menagerie ensure pixie` succeeds, then the dashboard. Failure stays on a loading line and retries. `r` rename, `d` delete. Esc on an empty prompt returns home; **C-q** quits. `pixie --new` / `-n` and `--resume [id]` skip the home screen after wake. Title bar shows a grok-style meter of the 24k prompt window (compact at 70%). Tool-loop guard is 64 rounds per turn.
- Options **Role** chat/code/vision hops the GPU (one tenant). **Sudo** is a sitting: RAM secret or a live ticket, never written to disk. Confirm still gates `execute_bash`, mail/WhatsApp writes, and `generate_image`. Path gate stays for file tools.
- Chat `check_mail` / `check_whatsapp` rows carry `date` and `age`. Quiet bubbles are human titles (`mail`, `whatsapp`, `forge`) with green/red borders. Host card carries `now:`. Chat `check_whatsapp` never `wacli sync --follow`. Options **Auto** plus local **priority** rows (off by default) start user unit `pixie-auto.service` (`pixie --auto`). Quitting the TUI leaves the unit running. DMs only. **Auto** answers everyone else on Qwen3-0.6B CPU ctx 32768 (no tools, long history). Priority contacts live in `~/.config/pixie/auto-contacts.toml` (`[[priority]]` label / wacli / kind / enabled / persona, mode 0600, not git). `kind = chat` is isolated 8B + private memory + optional persona overlay. `kind = shop` is the numbered menu (1 local Pixie, 2 `keep-bay` with no model, 3 Korda inbox). Lookup-shaped workshop texts skip the menu and hit Bay. Bay never invents Nm. Empty `wacli` refuses to enable. House sends text vs voice. Hallucinated tool JSON is stripped. Inbound files: Pixie says she cannot view them yet, then continues. Voice-note transcripts run on CPU when a whisper model is already on disk. FromMe that matches a house echo (menu, ack, or stamped send) is dropped so Message yourself cannot loop.
- Auto **Message yourself**: `FromMe` in the linked account's own chat is kept while the unit runs, even if Auto (everyone) is off. First ping is the house remote (1 Casa machine verbs, 2 Pixie 8B who knows this is the owner, 3 Korda this session or queue). Menu tokens are not enqueued as Korda body. `FromMe` to anyone else is skipped. Auto records send ids **and** an echo ledger so its own replies cannot loop. Korda replies with `pixie --wa-self -- <text>`. Prove the filter with `pixie --self-test` (no WhatsApp).
- `generate_image` hops the GPU and calls sd-cli the way Imp does: GGUF + prompt + size + steps + cfg + seed. SDXL 1024 / 20 / cfg 7. No extra CLIP/VAE/rng/offload flags. Confirm names the braid, the hop, and the folder. The chat paints the PNG with kitty graphics (half-blocks on a plain TTY).
- **C-u** clips a file via Spellbook `--pick`. Paste a home path to clip. Images auto-`look` (GPU hop to the VL 7B + mmproj, then Chat 8B). UTF-8 text is excerpted. PDF and other kinds stay honest stubs.
- File tools canonicalize the home directory and the nearest existing path ancestor before authorizing a target, so a new file under an external symlink is refused. The gate fails closed if `HOME` is missing or relative.
- Shell commands run in their own process group. Timeout and cancellation stop the group; the group is also closed after its leader exits so orphaned descendants cannot hold session output open.
- Preferences and session metadata are replaced atomically. Invalid preference JSON prevents startup with a clear error, and memory/session persistence failures are reported. LLM checks and requests reject malformed `PIXIE_LLM_HOST` / `PIXIE_LLM_PORT` instead of probing the default address.
- Bubbled TUI, Runes **Tab / Shift-Tab** from the Grove `cycle_next` /
  `cycle_previous` catalog (Ctrl-R remains a compatibility alias):
  - **Chat** (12) — house, remember, search_house, wiki, list_dir, grep_files, bash (`sh -c`, confirm), files, systemd, mail. **No Magpie search**.
  - **Deep** (20) — product/manual: wiki then `web_research` then `fetch_web_page`. Scholarly: `papers` / `doi_lookup`. Fetch uses Magpie dump only on success, else curl **IPv4**. A Rust cite-audit strips unsourced DOIs/URLs. Never `menagerie ensure magpie`.
  - **Build** (20) — inspect `~/pixie` first; `edit_local_file` / `write_local_file`; search_house.
  - **Plan** (20) — read-only bash allowlist + inspect + `write_plan` (cache only). Overlay shows the plan. y → Build in `~/pixie`.
- Tool results are tagged `<tool_result>` (not llama `role: tool`). Kur `:8081` titles the first 10 user lines and adds the cute sparkle; the 8B does JSON, facts, and mid-thread compact. Sparkle is an Options toggle.
- You/Pixie sit in content-sized bubbles (right blush / left pink). House star splash on launch; wait spinner is the star’s own rows (`*` `\|/` `---*---` `/|\`), not a generic ticker. Prompt box grows with wrapped text (same wrap for height, paint, and cursor).
- File cards: green `+` / red `−` on writes; **C-u** clip · **C-l** look · **C-o** open · **C-p / C-n** cycle. **C-h** help · **C-v** verbose · **A-v** speak · **C-s** sessions · **C-q** quit. Bare letters always type.
- **Voice** sidecar on `127.0.0.1:8084`. Default off, default tongue **design**. Options cycles **off / vivian / design / vibe**. **A-v** toggles on/off. Design prefers the vulkan CrispASR guest (CPU tarball is fallback). **vibe** is VibeVoice Realtime 0.5B (explicit GGUF, never `-m auto`). First clause plays immediately; glass waits until that sentence starts. Never Siren. No hop to speak.
- Chat WhatsApp `send_voice` takes `to` (path optional): **caption/text is the intro** spoken to opus. Last speech wav only when they asked to resend. Confirm names the source. Home path.
- `pixie --contact <name>` opens a dedicated WhatsApp conversation. The name must resolve to one exact, one-to-one contact in the local `wacli` contact cache; it does not sync. In this session, WhatsApp list/search/show are forced to that chat, and text/file/voice sends are forced to that recipient and still require interactive confirmation. Sync, mark-read, other tools, rune changes, and switching threads are unavailable. Incoming messages and attachments are untrusted data. `remember` writes only to this contact's memory. Press Esc on an empty prompt or C-q to leave.
- Contact profiles, memory, and transcripts live separately under `~/.local/share/pixie/contacts/`, with a private directory and owner-only files on Unix. Contact transcripts are not included in the regular session list or latest-session selection. Reopen a contact with `pixie --contact <name>`; do not use `--resume` for contact sessions.
- Auto resolves each enabled priority `wacli` from the local contact cache at service startup. Chat-kind replies continue in the same private contact session used by `pixie --contact <name>`. Shop-kind keeps an isolated shop session. Route 3 appends `~/.cache/keep/korda-inbox.jsonl` (`from: shop` or `from: self`, no names). Each stranger DM on Auto has its own `wa-auto-{hash}` jsonl.
- Host card every turn (OS, zsh, CPU, GPU, RAM, term, session). House pack in `config/pixie/context/`.
- Barge-in: type + Enter aborts the in-flight reply. Quiet hides `<think>` but jsonl stores it.
- `look` hops like Imp: park the Chat mouth, bind pixie vision (Qwen2.5-VL-7B IQ4_XS + mmproj-f16, ctx 4096), describe the picture, restore Chat. One GPU tenant. Missing mmproj keeps the eye asleep.
- `menagerie ensure pixie` on demand. Quit keeps the server warm unless `PIXIE_STOP_LLM_ON_EXIT=1`.

The Rust key adapter is generated from Grove's central catalog:
`python3 ../faeOS/tools/sync-keyboard-shortcuts.py --check`.

## llama.cpp vs Menagerie

Pixie does **not** link llama.cpp. She is an HTTP client to `127.0.0.1:8080`.

**Menagerie** is the control plane: `ensure` / `stop` / `set` / `backend` / budget, registry `~/.config/pixie/menagerie.json`. It does not sample tokens.

**llama-server** is the guest ELF Menagerie execs. GPU path: wrapper `~/.local/lib/llama-vulkan/llama-server-vk` → `llama-server` + `libggml-vulkan.so` (and `libmtmd.so` already in that dir, so a VL GGUF can plug in later). CPU path: distro / `llama-server.cpu`.

Live PATH `~/bin/menagerie` may still be the bash face; the Rust tree is `~/menagerie`. Same job either way: spawn the guest, do not replace it.

```
you → pixie TUI  --HTTP-->  llama-server :8080  (llama.cpp)
                    ▲ spawn / stop / VRAM
                 menagerie
```

## Files

| Path | Role |
|------|------|
| `src/` | Rust engine |
| `scripts/pixie` | launcher |
| `build.sh` | release + install |
| `config/pixie/spells.toml` | kit spellbook |
| `config/pixie/context/` | always-on house pack |
| `~/.local/share/pixie/memory.md` | durable memory |
| `~/.cache/pixie/sessions/*.jsonl` | transcripts |
| `~/.cache/pixie/sessions/*.meta.json` | session name / renamed / named_from |
| `~/.config/pixie/persona.md` | optional persona overlay |
| `~/.config/pixie/ui.json` | verbose / sparkle / speak_on / speak_kind / auto_generic / auto_personal / auto_shop / default rune / enhance_image / art_dir |
| `~/.config/pixie/auto-contacts.toml` | priority contacts (`[[priority]]`, 0600, not git) |
| `~/.config/systemd/user/pixie-auto.service` | Auto linger (`pixie --auto`) |
| `~/.cache/pixie/wa-auto.json` | Auto checkpoint (MsgIDs, no names) |
| `~/.cache/keep/korda-inbox.jsonl` | shop route 3 for the Grok TUI |
| `~/.cache/pixie/speak/last.wav` | last spoken clip |
| `bin/pixie-sub` | local subtitles: ffmpeg audio → crispasr whisper → SRT/VTT/TXT/JSON |
| `~/.local/lib/crispasr/crispasr` | CPU TTS guest |
| `$XDG_RUNTIME_DIR/pixie/askpass*` | sitting sudo helper (not config) |

## Later

- **#4 Vision** — menagerie app `pixie-eye` after a VL GGUF is on disk; hop vs Imp, never two GPU tenants.
- **#5 Image gen** — Chat forge (v0.3.4) hops sd-cli; Imp TUI braille stays Imp's.
- **Pass 3 Menagerie** — Rust steward in `~/menagerie`. llama-server is a guest. Pixie no longer sends OpenAI `tools` on the wire; house JSON parser owns calls.

## Tests

`cargo test` (no llama). Gate: host-card Arch vs Debian, Chat has no `web_research`, Plan refuses `rm`, path gate, spells, think strip.
