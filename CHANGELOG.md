# Pixie changelog

## v0.3.37 the pane turns to face the recap (2026-12-24)

- A visible recap still hid in plain sight: the compact bubble is inserted at the snapshot point, mid-history, while the pane sat parked at the live bottom — so a successful compaction showed nothing where you were looking. When a recap lands with recaps visible, the pane now scrolls just far enough to park the newest recap's bottom at the pane bottom (one-shot, then normal scrolling resumes). The direct `/compact view|show|hide|on|off` toggle spells are back in the slash dispatcher as a belt-and-braces path beside the picker. 161 tests pass.

## v0.3.36 manual /compact works again (2026-12-24)

- Braid-only compacts: after a successful compaction the window is light, so `should_compact` said "no" — and the manual `/compact` retry loop bowed to it and returned an empty recap without even trying. The gate is gone from `maybe_compact`; a hand-called compact always runs (auto-compact still gated by `should_compact` elsewhere), and `request_compact` still refuses an empty seed. 160 tests pass.

## v0.3.35 /compact gets its own picker (2026-12-24)

- `/compact` and `/compact view` were two different verbs wearing one word. Now `/compact` braids as before, and `/compact ` (space) pops a picker like `/model`: "braid a compact now" or "view the recap in the pane", arrow-key and type-to-filter. The options card gained a Compact row (recap visible/hidden, enter or ◀▶ toggles).

## v0.3.34 the compact recap can be seen (2026-12-24)

- The compact blob used to be invisible — you could watch the bar drop and never know what the recap said. `/compact view` (or show/hide/on/off) toggles the recap as a dim "✦ compact ✦" bubble in the pane, persisted in ui.json like the other toggles; plain `/compact` still braids one.

## v0.3.33 one tongue, compacts that land (2026-12-24)

- Two tongue guests could end up sharing port 8084 (SO_REUSEPORT) and the kernel bounced each clip's connection between them — one sentence, two voices. `ensure_tongue` now holds its lock across the whole spawn+wait, and clears any leaked guest before spawning, so exactly one server ever owns the port.
- The vibe tongue never spoke: its model file was a truncated download (176 MB of ~698 MB — the loader refused it with a tensor-bounds error). Re-fetched `vibevoice-realtime-0.5b-q4_k.gguf` from the engine author's repo (cstr/vibevoice-realtime-0.5b-GGUF) and verified a real synthesis.
- Compaction mostly failed silently: the recap rode the chat mouth with a 30 s timeout (killed whenever a turn was in flight), never retried, and was thrown away if any entry landed mid-run. Now: 120 s timeout at temperature 0.2 with an 800-token cap, three attempts, and the compact commits at its snapshot point instead of being discarded — turns that land while it computes keep their place in the window. 159 tests pass.

## v0.3.32 bubbles that draw what they measure (2026-12-24)

- The bubble renderer and the height estimate disagreed: heights used Pixie's hard column wrap, the render used ratatui's word wrap — different algorithms that can produce different line counts, so the tail of long replies could fall off the bottom of its bubble. Both now run through one span-aware `wrap_line`, so what is measured is exactly what is drawn (diff colors and kitty image placeholders ride through intact).
- Zoom-out guard: a narrow chat pane (heavy ctrl+-) could hit a `clamp` with min > max and panic mid-frame; the bubble width clamp is now legal at any pane width.
- Zoom-friendly by construction: wrapping is by display columns (wide CJK/emoji counted correctly), so terminal font zoom in either direction just reflows — nothing clips.

## v0.3.31 steady voice, honest ceilings (2026-12-24)

- The tongue now sings with one voice: the TTS guest gets a fixed `--seed` (0 made the VoiceDesign tongue roll a fresh timbre for every sentence — the drift you could hear mid-reply). Verified deterministic: same text + seed twice produces identical audio apart from the watermark payload.
- Numbered lists no longer shatter the speech units: "1." / "2." / "3.14" glue to the text that follows instead of becoming their own spoken fragments, so the tongue no longer stops mid-sentence and restarts on list-style answers.
- Replies that hit the token ceiling are no longer silent about it: the ceiling went 2048 → 8192 tokens, `finish_reason: length` is detected in the stream, and a cut reply gets an honest "…reply hit the token ceiling — say \"go on\" for the rest" marker. If a reply still looks short *without* the marker, it is a display question, not a compute one.

## v0.3.30 image slot lives in menagerie (2026-12-24)

- The chosen image model is now the menagerie `pixie` `image` slot, not a ui.json-only pref. `/image <name>` writes both (menagerie first, ui.json as fallback note if the steward refuses), so menagerie's per-function picker and Pixie's always agree, and other house tools can see which generator Pixie will use.
- `image_model()` resolves the menagerie slot first and falls back to the old ui.json value, so nothing breaks on houses without the new slot.

## v0.3.29 tts out of the chat list (2026-12-24)

- `/model` (and the auto-reply picker) no longer offer TTS weights (`kokoro`, `qwen3-tts`); they pair with the menagerie upgrade that kind-guards slots and lists every tenant function.

## v0.3.28 encoder path fix (2026-12-24)

- The qwen-image `llm` key names another registry entry; it is now resolved through the registry (falling back to a plain models-dir path) instead of being treated as a literal filename — the missing `-Q2_K.gguf` suffix made sd-cli fail with "the forge wrote no picture".

## v0.3.27 registry key fix (2026-12-24)

- qwen-image companion lookup used the file *name* (with `.gguf`) against registry keys that carry no extension, so `/wish` failed with "no text encoder registered". Now matches on the file stem.

## v0.3.26 qwen-image forge (2026-12-24)

- The forge knows Qwen-Image 2.1 Turbo now: standalone denoiser + Qwen3-VL text encoder (`--llm`) + separate VAE, 8 steps at CFG 1 on the checkpoint's fixed sigma schedule, flash attention, 1024×1024. Companion weights are registered on the model's menagerie entry (`llm`/`vae` keys); missing ones fail with an honest message instead of a silent empty output.
- `/image` lists it like any other generator — pick it and `/wish` runs the whole pipeline through the usual hop (LLM parked → paint → Pixie wakes). Verified end to end on the house GPU: ~158 s per 1024² picture (13 s/step on Vulkan, VAE decode auto-tiles when memory is tight).
- Housekeeping: the Qwen3-VL text-encoder gguf is renamed to what it actually is (`Qwen3VL-8B-Instruct-Uncensored-text-encoder-Q2_K`) and no longer shows up in the `/model` chat list or the `/image` generator list; chat models also exclude `mmproj` files.

## v0.3.25 slash args just work (2026-12-23)

- Typing arguments after a slash command no longer reads as "unknown command": matching is by the command word, so `/wish a cat on the moon` stays known all the way through. The live hint goes quiet once free text starts.
- `/wish` menu entry reworded — everything after `/wish` is the prompt, no placeholder syntax to learn.

## v0.3.24 context tokens, /plan, model choice (2026-12-23)

- **Context bar in tokens:** the chat title now shows `~{used}/{ceiling} tok` next to the prompt-window meter — estimated tokens used so far (chars/4) against the live model's context window (e.g. `~6.3k/16k tok`).
- **`/plan [view|drop|build]`** — planning mode upgrade: view the session plan any time (painted as a card in the braid), drop it, or approve-and-hop to Build from the prompt (same transition logging as the post-plan menu). Build now also works through the active plan step by step, naming the step before each move.
- **`/image [name]`** — pick the image generator for `/wish` and chat `generate_image` from the menagerie-registered image models (`kind: image`). No arg cycles; with an argument a floating picker filters as you type (Up/Down, Tab completes, Enter saves to prefs). The forge uses the picked model before falling back to the imp slot / SDXL / SD-turbo defaults.
- **`/auto [model]`** — choose the model Auto (everyone else / away) replies with instead of the default. Saved to prefs; the auto unit applies it to the `pixie-auto` menagerie app at startup. Same popup picker mechanics as `/model`.
- `/model`, `/image` and `/auto` share one picker implementation; the `/model` popup title now reflects which list is shown.

## v0.3.23 undo, wish, model picker (2026-12-23)

- `/undo` — every local file Pixie writes or edits is journaled; `/undo` reverts the last file-touch card (repeated calls walk back one step at a time). Bash-written files stay out of the journal.
- `/wish <prompt>` — image generation straight from the prompt: same `generate_image` path as chat (confirm-gated, abortable, paints the PNG in the braid).
- `/model <filter>` — popup model picker: after a space, a floating menu lists the registered chat models matching the typed filter (substring, case-insensitive). Up/Down move, Tab completes the highlighted name, Enter selects it and applies the Menagerie mouth-hop. Bare `/model` + Enter keeps the old cycle behavior; the picker is refused in contact sessions like the command.
- Slash hint no longer overwrites the status line while the model picker is up.

## v0.3.22 slash commands (2026-12-23)

- The TUI prompt now has a **slash-command system** with a floating popup: typing `/` opens a bordered command menu above the prompt box (matching commands + descriptions, live-filtered as you type, Up/Down to move, Tab to complete, Enter executes an exact command or completes an incomplete one). Unknown commands no longer fall through to the model as chat text.
- Commands: `/help`, `/model [name]` (prefix-matches registered chat models, no arg cycles; applies through the Menagerie mouth-hop), `/rune <chat|deep|build|plan>` (same hop and transition logging as Tab cycling), `/sudo` (same ticket flow as Options), `/voice [on|off]`, `/compact` (real session compaction), `/sparkle`, `/verbose`, `/new` (fresh session in place, refused while busy). Arg-taking completions leave a trailing space ready for the argument.
- Toggles persist to prefs like the Options menu. `/model`, `/rune` and `/new` are refused inside WhatsApp contact sessions.
- Removed the dead `src/command.rs` stub parser (was never a module) and the unreachable half of the old inline slash branch that referenced a nonexistent `App::compact` field — the tree did not compile before this release, which is why Build-rune sessions could not rebuild Pixie herself.

## v0.3.21 research hop (2026-11-07)

- `curl_get` forces IPv4 (`-4`) so Wikimedia/DDG AAAA does not stall on a ULA-only hop.
- `fetch_web_page` treats Magpie dump **errors** as miss (exit ≠ 0 or “fetch failed” text) and falls through to curl. Magpie stderr is no longer shown as the page.
- DDG parser strips `&rut=` / utm trackers (including the glued `/&rut=` form) and drops duplicate URLs.
- Deep prompt: product/manual → wiki then `web_research` then fetch. `papers` only for scholarly asks. Do not invent kW or price when a fetch errors.
- WhatsApp QR / VIP editor still later.

## v0.3.20 research cite-audit (2026-11-07)

- Deep stays. New programmed tools: `papers` (Crossref) and `doi_lookup`. `fetch_web_page` falls back to curl if Magpie dump is empty.
- **cite-audit** (Rust, no model) strips DOIs/URLs that no tool put in the session proof pack, on TUI and Auto. Invented papers cannot leave the house.
- Chat-kind Auto may call `wiki` / `papers` / `doi_lookup` only. Chat rune still has no live web.

## v0.3.19 no echo loop + priority contacts (2026-11-06)

- Auto stamps every send (echo ledger + MsgID) and skips FromMe that match a house template or a recent echo, so Message yourself cannot eat its own tail. `pixie --wa-self -- <text>` is the stamped Korda door. Menu tokens (`1`/`2`/`3`/…) are not enqueued as Korda body.
- Options **Auto** plus one row per local **priority contact** (`~/.config/pixie/auto-contacts.toml`, 0600). `kind = shop` keeps the numbered Bay router. `kind = chat` is isolated 8B plus optional persona overlay. No live names in the crate. Each chat keeps its own session jsonl.

## v0.3.18 Gil house remote (2026-11-06)

- Message yourself is the owner's menu: **1 Casa** (status / bay / radio, no model), **2 Pixie** (8B who knows this is the owner), **3 Korda** (this Grok TUI if the session presence file is fresh, else the jsonl queue).
- Self-chat no longer uses the away prompt. Lookup-shaped texts still hit Bay. Shop-kind menu unchanged.

## v0.3.17 Auto + shop + chat VIP (2026-11-05)

- Options is three switches: **Auto** (everyone else, Qwen3-0.6B CPU ctx 32768 on `:8085`, no tools), **shop** (1 Pixie / 2 Bay / 3 Grok), **chat VIP** (8B, no tools, isolated memory). FromMe to other people stays skipped.
- Message yourself is a house remote while the unit runs: same 1 / 2 / 3, lookup-shaped texts hit Bay. Route 3 `from: self` in the Korda inbox.
- Auto generic does not steal the GPU from the 8B.

## v0.3.16 dual Auto + Bay (2026-11-05)

- Options splits Auto into a **chat VIP** row and a **shop** row (label from `~/.config/pixie/auto-contacts.toml`, mode 0600). Either flag starts `pixie-auto.service`. Other DMs stay silent.
- Shop first ping is a numbered menu: 1 local Pixie, 2 house search (`keep-bay`, no model), 3 Grok queue (`~/.cache/keep/korda-inbox.jsonl`). Lookup-shaped texts (aperto, torque, Nm, parafuso, fluido, óleo, procedimento) skip the menu and hit Bay. Bay never invents a number.
- Message yourself still works for house tests. Shop Auto needs `shop.wacli` in the local toml. Live JIDs stay off git.

## v0.3.15 Auto self-chat (2026-10-31)

- Auto keeps Gil's **Message yourself** notes (`FromMe` + linked account). Messages he sends to other people stay skipped. Auto's own sends are recorded so self-chat cannot loop.
- Poll no longer uses `--from-them`. Send to self adds `--allow-self`.
- `pixie --self-test` runs keep/skip + tool-strip fixtures (no follow, no send, no model).

## v0.3.14 WhatsApp Auto (2026-10-30)

- Options **Auto** (off by default). Starts user unit `pixie-auto.service` (`pixie --auto`). Quitting the TUI leaves it watching. Flip Auto off to stop the unit.
- New inbound DMs prompt Pixie as away. House sends the words: text/media/file → text (she says she cannot view files yet, then continues); voice notes and missed/unanswered inbound calls → voice note. No tool calls; hallucinated JSON is stripped.
- Owns `wacli sync --follow --presence-mode quiet`. Chat `check_whatsapp` still never `--follow`. Sends delegate to that follow process.
- Whisper transcript when `~/.local/share/pixie/models/ggml-small.bin` (or base/tiny) is on disk. CPU oneshot, never `--backend vibevoice` / `-m auto`. Missing model: still reply, no transcript.
- Tests never start wacli, CrispASR, paplay, or ffmpeg.

## v0.3.13 design on Vulkan, vibe as the fast tongue (2026-10-30)

- Park CrispASR 0.8.48 **vulkan** at `~/.local/lib/crispasr-vulkan/`. CPU tarball stays. Design prefers GPU; `--no-gpu` only on the CPU guest. Fallback if vulkan missing or bind fails.
- Tongue **vibe**: VibeVoice Realtime 0.5B (`vibevoice-tts` + explicit Q4_K + Emma pack). Never `-m auto`. Options cycle off / vivian / design / vibe. Default stays design.
- Measured on this **RX 5700 XT / RADV**: VoiceDesign short clause `Hi. I am Pixie.` → **1.6 s audio in 1.22 s (RTF 0.764)** vs CPU RTF 2.14. Codes 762 ms, codec 460 ms. Not RDNA4’s 0.5, still ~2.8× the CPU guest.

## v0.3.12 speak the intro, skip the sparkles (2026-10-30)

- `check_whatsapp` `norm_args` keeps `caption`/`path`/`file`. `send_voice` speaks that caption. Confirm names the caption or “last speech”. Last wav only when caption/text/path are empty.
- TTS speaks `spoken_plain`: drop fences, URLs, paths, markdown; map laughs/yawns/gasps/etc to words; strip the rest of the pictographs. Glass keeps the raw reply.
- First clause plays immediately. Glass waits for that sentence to start (`Heard`) so text meets sound. 8 s dump if the first PCM never arrives.
- VibeVoice is compiled into CrispASR 0.8.48. No VibeVoice GGUF on disk; a probe without `-m` started an ASR fetch and was killed. Design stays. Vulkan still a follow-up.

## v0.3.11 hear design while she talks (2026-10-30)

- Default tongue is **design**. A-v still toggles. Options still cycles off / vivian / design.
- Streaming conductor: sentences play as they land; the next sentence synths while the last one plays. `last.wav` is the concat of the turn. Tests never start CrispASR or play.
- `send_voice` with `to` and no path speaks `caption`/`text` (else last speech) to opus and sends `wacli send file --ptt`. Confirm still gates it.

## v0.3.10 two tongues, faster vivian (2026-10-30)

- vivian stays the default. Options Voice cycles off → vivian → design. **A-v** (Alt+v) toggles speak on/off and keeps the last tongue. Super+v is i3 split-v and never reaches the TUI. Bare `v` types. `C-v` stays verbose.
- CPU sidecar uses physical cores minus two (`-t 14` on this 3950X) plus matching OpenBLAS/OMP. Short oneshot clips use fewer threads. Same CrispASR guest, no GPU hop.
- VoiceDesign 1.7B is the second tongue (`design`). Missing GGUF sleeps honestly. Switching tongue restarts `:8084`.
- Chat `check_whatsapp` `send_file` / `send_voice` (confirm, `$HOME` path). PNG and last speech WAV go through `wacli send file`.

## v0.3.9 spoken tongue (2026-10-30)

- Options **Voice** (default off) and empty-prompt `v` speak the final Pixie reply. `C-v` stays verbose. Bare letters still type.
- CPU CrispASR sidecar on `:8084` (no hop, no GPU). Speaker `vivian` plus a short all-ages fairy instruct. Playback is `paplay` / `pw-play`, never Siren.
- Missing guest or codec stays an honest sleep. Tests never start CrispASR or play audio.

## v0.3.8 real pictures, clips, eye (2026-10-30)

- Image bubbles paint the real PNG through kitty's graphics protocol (unicode placeholders, Magpie's framing). TTY fallback is unlabeled half-blocks.
- **C-u** suspends Pixie and opens Spellbook `--pick` to clip a file. Paste of a home path or `file://` URI clips too. Images land on the you-bubble; UTF-8 text is excerpted (24k); other kinds say they cannot be seen yet.
- `look` hops the GPU: park the 8B, `menagerie ensure pixie --slot vision` with `--mmproj`, OpenAI `image_url`, restore `--slot chat`. Attached pictures are looked once before the 8B speaks. Tests never hop. Missing mmproj stays an honest sleep.

## v0.3.7 sharper picture, speak after hop (2026-10-30)

- Image bubble is 72×32 half-blocks with Lanczos, not 56×18 Triangle.
- `/health` 503 (llama still loading) is no longer treated as ready. Hop waits up to 60s for 200. Empty post-tool rounds retry, then nudge her to speak.

## v0.3.6 forge matches Imp (2026-10-30)

- White canvases were extra sd-cli flags, not Red vs Rust. Imp's working command is `LD_LIBRARY_PATH=$HOME/.local/lib/sd sd-cli -m GGUF -p PROMPT -W -H --steps --cfg-scale --seed -1 -o`. Pixie had been passing `--rng cpu`, `--offload-to-cpu`, `--backend te=cpu,vae=cpu`, `dpm++2m`, and sidecar CLIP/VAE files. Imp uses CUDA RNG and `euler_a` defaults, GGUF only, SDXL 1024 / 20 / cfg 7.
- Imp's art path is still Red + sd-cli. The launcher uses a few lines of Python only to read menagerie.json.

## v0.3.5 forge RNG, ask the braid (2026-10-30)

- sd-cli on this AMD card uses `--rng cpu` / `--sampler-rng cpu`. Default CUDA RNG painted a 1024 white canvas.
- First confirm says she will braid the wish. After the 8B expands it, a second confirm shows the prompt (`paint this?`). `n` keeps your words.
- Hop waits until the mouth answers again so the Pixie bubble can follow the picture. Blank PNGs are an error. Image cards stay human even with verbose on.

## v0.3.4 forge, human cards, fairy voice (2026-10-30)

- `generate_image` forges a PNG with sd-cli after hopping the GPU. Best hand on this 8 GB card is SDXL Q8 at 1024, 28 steps, cfg 7, dpm++2m; turbo (512/4/euler) only if SDXL is missing.
- Confirm names the hop and the save folder. Options **Enhance** and **Art** (default `~/pixie_art`). The 8B braids a richer prompt after you approve, while she is still on the card.
- Chat paints the picture as half-block pixels, then Pixie's reply. C-o opens a viewer. Busy prompt shows phase + timer (`braiding` / `parking` / `forging` / `waking`).
- Tool cards use human titles (`mail`, `whatsapp`, `forge`, `shell`) with green/red borders. Quiet body is the story, not the tool name twice.
- PERSONA lets the 8B answer in her own voice. Tool turns stay exact JSON.

## v0.3.3 kitchen, time, hop (2026-10-29)

- Splash holds the star until `menagerie ensure pixie` succeeds. Failure stays on a loading line and retries; it does not open the dashboard.
- Options Sudo sitting no longer deadlocks after password (one seat lock; `enable_sitting`; `SudoReady`).
- Host card carries local `now:` and the resident mouth. Mail and WhatsApp rows carry `date` + `age`.
- Chat `check_whatsapp` (wacli JSON, never `--follow`) and a full `check_mail` kitchen. Quiet bubbles are human lines. Writes confirm-gated.
- `generate_image` hops the GPU: park Pixie, Imp image hand, restore Pixie.
- Build inspects the named house tree; 32 rounds. Options Role chat/code/vision.
- House pack cap 4000. Wacli in the context pack.

## v0.3.2 safer house boundaries (2026-10-26)

- File tools resolve existing path ancestors before checking the home boundary, including new descendants beneath symlinks; missing or relative `HOME` is rejected instead of widening access.
- Shell commands run in a dedicated process group. Cancellation and timeouts stop the group, and a completed shell cannot leave a background child holding Pixie's output pipes open.
- UI preferences and session metadata use atomic replacement. Malformed preferences and memory/session persistence failures now report errors rather than silently pretending to succeed.
- LLM health checks and requests reject malformed `PIXIE_LLM_HOST` / `PIXIE_LLM_PORT` instead of probing a fallback address.
- Evidence: `cargo test --offline --locked` (77 passing); `cargo check --offline --locked --all-targets`.

## v0.3.1 dashboard, thread bar, sitting sudo (2026-10-25)

- Home screen: house star, New / Options, every thread as a two-line row (name + kur blurb). `d` deletes (y). Esc in an empty chat returns here; C-q still quits.
- Thread meter in the chat title from the 24k prompt window. Compact still at 70%.
- 8B wakes when you enter a thread, not on the splash.
- Options **Sudo**: off, or a sitting RAM secret / existing ticket. `pixie --askpass` + `$XDG_RUNTIME_DIR` socket. Never ui.json / jsonl / argv. 15 min idle drops it. Confirm still on bash.
- Failed plan writes and sitting-sudo setup errors are surfaced; sitting mode is enabled only after the helper wrapper and socket are ready.

## v0.3.0 door, names, endless thread (2026-10-25)

- Bare `pixie` opens Resume / New / Options after the splash. `--new` and `--resume [id]` skip the door.
- Session names live in `<id>.meta.json`. Kur titles the first 10 user lines; `r` on the list is sticky and stops auto-retitling.
- After a finished reply, if the 24k prompt window is ≥ 70% full, the 8B writes a `compact` recap. TUI keeps the full transcript. Tool-loop guard is 64 rounds per turn.
- Options: model / backend / ctx (via menagerie set/backend/ensure), persona overlay, sparkle, verbose, default rune. Eye stays asleep. Imp is a GPU hop note.
- llama.cpp stays the guest sampler. Menagerie shepherds it. No VL GGUF on this cut.

## v0.2.6 keep the thread (2026-10-25)

- Bare `pixie` resumes the latest jsonl. `pixie --new` (`-n`) starts a blank session. C-s lists chats (enter load, n new).
- On quit, kur recaps 4–8 durable bullets into `memory.md` if the mouth is already up. Never blocks the glass; skips radio/secrets.
- Memory inject 6k, file 24k. LLM history is a 24k-char window (oldest tools drop first), not a magic 14 entries.
- Pixie mouth ctx **16384** in the house registry (GPU). 32k/40k stays a later CPU/KV-quant pass.

## v0.2.5 think + tool (2026-10-25)

- Each round's `<think>` is committed on the tool card. A tool call no longer wipes the thought.
- Verbose paints two tracks: `think 1`, `think 2`, … and `tool 1 · name`, `tool 2 · name`, … both stay in the chat.

## v0.2.4 TUI replies (2026-10-25)

- Clip bubbles that start above the viewport. A verbose think/tool taller than the pane no longer paints an empty chat (replies vanishing).
- Footer labels **C-v verbose** (pink when on). C-v works while she is busy. C-h stays help.
- Live JSON hide only when the speech *is* a tool object. A normal reply that mentions a tool stays visible.
- SmolLM sparkle runs on the worker thread so the TUI does not freeze on Done.

## v0.2.3 harness (2026-10-25)

- TUI glass: file cards teach C-o/C-l/C-n/C-p. Quiet tools show the tool name. Live JSON is `calling {name}…`, not a Pixie speech bubble.
- Typing: key Press only; SGR mouse CSI stripped from insert/paste. sudo cannot paint on the alternate screen (`setsid` + `SUDO_ASKPASS=/bin/false`).


- Tool results are `<tool_result>` on `role: user`, never llama `role: tool`. Harness nudges tagged `<harness>`.
- Chat 12 rounds; Build/Deep/Plan 20. `list_dir $HOME` / `.config` capped. Inspect Pixie in `~/pixie`.
- Chat/Build `execute_bash` uses `sh -c` so `&&` works. Plan stays argv allowlist.
- Plan writes cache only; overlay shows the full plan. Approve → Build in `~/pixie`.
- Keys: no bare letters. C-h help, C-o open, C-l look, C-v verbose, C-q quit, C-n/C-p files. Type `ok` without opening a file.
- SmolLM (kur :8081) writes the one-line sparkle. 8B stays JSON/facts.
- Host card: OS, zsh, CPU, GPU driver, RAM, term, session.
- Restored `faeOS/faeOSplan.md`; removed junk `~/.config/plan/*.sh`.
- Evidence: `cargo test --offline` 49 pass.

## v0.2.2 tools (2026-10-16)

- Native llama tool_calls: keep up to 4, not only the first.
- JSON Schema arrays stay arrays. History keeps every tool result in the window.
- `list_dir` and `grep_files` (in-process walk, no rg/grep binary). `edit_local_file` unique replace. Build gets `search_house`.
- `apply_patch` / `str_replace` alias to edit, not a full-file clobber.
- Evidence: `cargo test` 44 pass (no llama).

## v0.2.1 TUI feel (2026-10-16)

- Splash holds 1.5s (star poses ~350 ms). Wait lines rotate every 5s.
- Prompt box grows with wrapped text; left/right/home/end move the cursor.
- Prompt wrap is display-width (one wrap for height, paint, and cursor) so a second line no longer stomps the first.
- Content-sized chat bubbles (you right / Pixie left).
- Tab / Shift-Tab cycle Runes; digits `1`–`4` type into the prompt.
- Launch splash and wait spinner are frames of the house star (`assets/sigils/pixie.txt`).
- File cards: green `+` / red `−`, `l` look, `o` open in `$EDITOR`.
- Evidence: `cargo test` 38 pass (no llama).

## v0.2.0 rust familiar (2026-10-16)

- Pixie engine is Rust (`src/`, `./build.sh install --house`). Python `bin/pixie` retired.
- Host card from `/etc/os-release` + package manager so she stops inventing `apt` on Arch.
- Chat rune has no Magpie search (GPU + time). Deep uses light DDG HTML + `magpie browse --dump`.
- Barge-in, verbose think (`v` / `-v`), Plan bash allowlist, path gate on read and write.
- Evidence: `cargo test` 23 pass (no llama).

## v1.1.2 nap (2026-10-11)

- Numbered nap. Offline-first local AI agent stack, source-only kit.


## v0.1-stack (2026-09-26)

- Initial public stack: pixie + ask + imp + menagerie (ports 8080/8090/8082).
- Seeds sanitized (no host/user/PII). Models + libs stay on-machine.
- Evidence: unittest 41 pass; 1 pytest-only file (`test_imp.py`) needs pytest.
