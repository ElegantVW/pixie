# pixie-sub — local subtitles

Video in, `.srt` out. No cloud, no whisper.cpp by hand, no Python.

```
pixie-sub movie.mp4                 # movie.srt next to it
pixie-sub -l pt movie.mkv           # force Portuguese
pixie-sub -f vtt -o /tmp/caps clip.webm
pixie-sub -ng -t 8 long.mp4         # park the GPU llama first
```

## Pipeline

1. `ffmpeg -vn -ac 1 -ar 16000 -c:a pcm_s16le` → temp wav (crispasr's native shape).
2. `crispasr --backend whisper -m auto -of BASE -osrt --vad -sp` → subtitle file.
3. Temp wav removed on exit.

## Why whisper

Capability matrix from `--list-backends-json` (crispasr 0.8.48):

| backend | native ts | word ts | VAD | punc | translate |
|---------|-----------|---------|-----|------|-----------|
| whisper | yes | yes | internal | native | yes |
| nemotron / parakeet / canary / cohere / granite | — | yes | — | model | canary/granite |
| voxtral | — | — | — | — | yes |

Whisper is the only backend with native timestamps *and* internal VAD *and* native
punctuation. The LLM backends need `-am` (CTC aligner) for word timestamps and have
no internal VAD, so segments get stitched by hand. `-b parakeet` still works if you
want the accuracy and accept coarser cues.

## Flags that cost time

- `-of FNAME` takes the path **without** extension. crispasr appends `.srt`/`.vtt`/`.txt`/`.json`.
- `--vad` is long-form only. `-vad` → `error: unknown argument: -vad`.
- `-sp` splits cues at sentence-ending punctuation. Without it you get 5-second blocks;
  on a 45 s clip that is 9 cues instead of 17. `--no-split` turns it off.
- `-m auto` resolves `ggml-base.bin` (~147 MB) for the whisper backend. Naming a size
  (`-m small`, `-m large-v3`) does **not** work — every size resolves back to base.
  Pass a real path for a bigger model.
- `-ng` disables GPU on the vulkan build. Needed when the card is holding a llama tenant.
- `-m auto` with a *cached* parakeet file still fails: the model name resolves to a
  backend alias (`parakeet-ja`) that is not in the build. Pass `--backend parakeet -m <path>`.

## Options

```
-o FNAME   output path without extension (default: next to VIDEO)
-l LANG    spoken language (default: auto-detect)
-m MODEL   auto, or a path to .bin/.gguf
-b BACKEND whisper|parakeet|canary|cohere|qwen3|qwen3-1.7b|mega-asr|voxtral|voxtral4b|granite
-f FMT     srt (default) | vtt | txt | json
-t N       threads (default: cores/2 - 2, capped 14)
-ng        no GPU
--no-vad   fixed chunks instead of VAD
--no-split whole blocks instead of sentence cues
-ck N      chunk seconds when VAD is off
-ml N      max subtitle line length in characters
-bs N      beam size (default greedy)
-d MS      only the first MS ms of audio
-ot MS     time offset in ms
-pp        progress
-q         quiet: final path only
```

Errors follow the house shape: one plain sentence, then `next:` one step.

## Verified

crispasr 0.8.48 (git cc114d2b, backends cpu,vulkan), Vulkan0 = AMD Radeon RX 5700 XT.

- 45 s clip → 17 cues with `-sp`, 9 without. 2.5 s wall on GPU, same 17 cues with `-ng`.
- `-f vtt` emits a valid `WEBVTT` header.
- Silence-only wav → one `[BLANK_AUDIO]` cue, exit 0.
- Bad option, missing file, no args → usage + `next:` line.

## Not yet

- **Long-form.** A 93 min film has not been run end to end. `-pp` and `-t 14` are there
  for it; expect the vulkan build to want `-ng` if a llama tenant holds the card.
- **Bigger whisper.** `ggml-base` mishears proper nouns. `ggml-small`/`medium` need a
  manual download into `~/.cache/crispasr/` and `-m <path>`.
- **Scored silent film.** Nosferatu 1922 is 93 min of orchestral score with no dialogue.
  Bad test media for ASR — do not judge quality on it.
- **No mux.** The `.srt` lands beside the video; `ffmpeg -i v -i s -c:s mov_text` is
  still a human's job.
