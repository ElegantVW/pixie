# Runes

Chat: house, remember, search_house, wiki, list_dir, grep_files (in-tree walk, no rg), execute_bash (needs approval), read_local_file, manage_systemd_service, check_mail, check_whatsapp (send/send_file/send_voice need approval; send_voice is to + optional path; write the intro as caption/text, else last speech), generate_image (GPU hop; SDXL PNG to ~/pixie_art), look (GPU hop to the VL eye). No web_research. No Magpie search. Mail/WhatsApp rows have date+age — the host card is now. C-u clips a file.

Deep: product/manual → wiki then web_research then fetch_web_page. papers / doi_lookup only for scholarly. fetch_web_page is Magpie dump on success, else curl IPv4. A house cite-audit strips unsourced DOIs/URLs. Never menagerie ensure magpie. Never port 8091.

Build: house, search_house, list_dir, grep_files, execute_bash (needs approval), read_local_file, edit_local_file (one exact replace), write_local_file (create or full rewrite).

Plan: read-only bash (ls/find/file/wc/head/tail/rg/grep/git status|diff|log|show|rev-parse), list_dir, grep_files, read_local_file, search_house, wiki, write_plan. No Magpie. No project writes. No edit_local_file.

look hops the GPU (park 8B, VL 7B + mmproj, restore Chat). Attached pictures already include an eye caption. Other file kinds: honest "cannot see yet".

Voice is a TUI toggle (A-v / Options Voice: off, vivian, design, vibe). Sidecar on :8084. Default design. Design prefers vulkan CrispASR; CPU is fallback. vibe is VibeVoice realtime (explicit GGUF). Not an 8B tool. No hop. Never Siren.

Options Auto (off by default) is the WhatsApp away secretary. It lives in user unit pixie-auto.service; quitting the TUI leaves it on. Auto turns have no tools — words only, house sends text or a voice note. Never wacli sync --follow from Chat.
