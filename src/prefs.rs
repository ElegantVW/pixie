//! House knobs: ui.json, persona overlay, menagerie registry.

use crate::paths;
use crate::runes::RuneKey;
use serde_json::{json, Value};
use std::fs;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct UiPrefs {
    pub verbose: bool,
    pub sparkle: bool,
    pub speak_on: bool,
    pub speak_kind: String,
    pub auto_on: bool,
    pub auto_generic: bool,
    pub auto_personal: bool,
    pub auto_shop: bool,
    pub rune: RuneKey,
    pub build_audit_rounds: bool,
    pub sudo_less_safe: bool,
    pub enhance_image: bool,
    pub art_dir: String,
    pub image_model: String,
    pub auto_model: String,
    pub show_compact: bool,
    pub approve_mode: String,
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            verbose: false,
            sparkle: true,
            speak_on: false,
            speak_kind: "kokoro".into(),
            auto_on: false,
            auto_generic: false,
            auto_personal: false,
            auto_shop: false,
            rune: RuneKey::Chat,
            build_audit_rounds: true,
            sudo_less_safe: false,
            enhance_image: true,
            art_dir: "~/pixie_art".into(),
            image_model: String::new(),
            auto_model: String::new(),
            show_compact: false,
            approve_mode: "off".into(),
        }
    }
}

pub fn load_ui() -> anyhow::Result<UiPrefs> {
    load_ui_from(&paths::ui_path())
}

fn load_ui_from(path: &std::path::Path) -> anyhow::Result<UiPrefs> {
    let t = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(UiPrefs::default()),
        Err(error) => return Err(anyhow::anyhow!("reading {}: {error}", path.display())),
    };
    let v: Value =
        serde_json::from_str(&t).map_err(|e| anyhow::anyhow!("parsing {}: {e}", path.display()))?;
    let rune = v
        .get("rune")
        .and_then(|x| x.as_str())
        .and_then(RuneKey::from_str)
        .unwrap_or(RuneKey::Chat);
    Ok(UiPrefs {
        verbose: v.get("verbose").and_then(|x| x.as_bool()).unwrap_or(false),
        show_compact: v.get("show_compact").and_then(|x| x.as_bool()).unwrap_or(false),
        approve_mode: v
            .get("approve_mode")
            .and_then(|x| x.as_str())
            .unwrap_or("off")
            .to_string(),
        sparkle: v.get("sparkle").and_then(|x| x.as_bool()).unwrap_or(true),
        speak_on: v.get("speak_on").and_then(|x| x.as_bool()).unwrap_or(false),
        speak_kind: v
            .get("speak_kind")
            .and_then(|x| x.as_str())
            .unwrap_or("kokoro")
            .to_string(),
        auto_on: {
            let legacy = v.get("auto_on").and_then(|x| x.as_bool()).unwrap_or(false);
            let generic = v
                .get("auto_generic")
                .and_then(|x| x.as_bool())
                .unwrap_or(false);
            let personal = v
                .get("auto_personal")
                .and_then(|x| x.as_bool())
                .unwrap_or(legacy);
            let shop = v.get("auto_shop").and_then(|x| x.as_bool()).unwrap_or(false);
            generic || personal || shop
        },
        auto_generic: v
            .get("auto_generic")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        auto_personal: {
            let legacy = v.get("auto_on").and_then(|x| x.as_bool()).unwrap_or(false);
            v.get("auto_personal")
                .and_then(|x| x.as_bool())
                .unwrap_or(legacy)
        },
        auto_shop: v.get("auto_shop").and_then(|x| x.as_bool()).unwrap_or(false),
        rune,
        build_audit_rounds: v
            .get("build_audit_rounds")
            .and_then(|x| x.as_bool())
            .unwrap_or(true),
        sudo_less_safe: v
            .get("sudo_less_safe")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        enhance_image: v
            .get("enhance_image")
            .and_then(|x| x.as_bool())
            .unwrap_or(true),
        art_dir: v
            .get("art_dir")
            .and_then(|x| x.as_str())
            .unwrap_or("~/pixie_art")
            .to_string(),
        image_model: v
            .get("image_model")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        auto_model: v
            .get("auto_model")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
    })
}

pub fn save_ui(p: &UiPrefs) -> anyhow::Result<()> {
    let path = paths::ui_path();
    if let Some(d) = path.parent() {
        fs::create_dir_all(d).map_err(|e| anyhow::anyhow!("creating {}: {e}", d.display()))?;
    }
    let contents = json!({
        "verbose": p.verbose,
        "show_compact": p.show_compact,
        "approve_mode": p.approve_mode,
        "sparkle": p.sparkle,
        "speak_on": p.speak_on,
        "speak_kind": p.speak_kind,
        "auto_on": p.auto_generic || p.auto_personal || p.auto_shop,
        "auto_generic": p.auto_generic,
        "auto_personal": p.auto_personal,
        "auto_shop": p.auto_shop,
        "rune": p.rune.as_str(),
        "build_audit_rounds": p.build_audit_rounds,
        "sudo_less_safe": p.sudo_less_safe,
        "enhance_image": p.enhance_image,
        "art_dir": p.art_dir,
        "image_model": p.image_model,
        "auto_model": p.auto_model,
    })
    .to_string();
    paths::write_atomic(&path, contents.as_bytes())
        .map_err(|e| anyhow::anyhow!("writing {}: {e}", path.display()))
}

pub fn enhance_image() -> bool {
    load_ui().map(|p| p.enhance_image).unwrap_or(true)
}

pub fn auto_on() -> bool {
    load_ui().map(|p| p.auto_on).unwrap_or(false)
}

pub fn auto_generic() -> bool {
    load_ui().map(|p| p.auto_generic).unwrap_or(false)
}

pub fn auto_personal() -> bool {
    load_ui().map(|p| p.auto_personal).unwrap_or(false)
}

pub fn auto_shop() -> bool {
    load_ui().map(|p| p.auto_shop).unwrap_or(false)
}

pub fn art_dir() -> std::path::PathBuf {
    let raw = load_ui()
        .map(|p| p.art_dir)
        .unwrap_or_else(|_| "~/pixie_art".into());
    let home = paths::home();
    let p = if let Some(rest) = raw.strip_prefix("~/") {
        home.join(rest)
    } else if raw == "~" {
        home.join("pixie_art")
    } else {
        std::path::PathBuf::from(raw)
    };
    paths::assert_allowed(&p.display().to_string()).unwrap_or_else(|_| home.join("pixie_art"))
}

pub fn persona_text() -> Option<String> {
    let t = fs::read_to_string(paths::persona_path()).ok()?;
    let t = t.trim().to_string();
    if t.is_empty() {
        None
    } else {
        Some(t)
    }
}

#[derive(Clone, Debug)]
pub struct Mouth {
    pub model: String,
    pub backend: String,
    pub ctx: u32,
}

pub fn pixie_mouth() -> Mouth {
    let v = read_reg();
    let app = v.pointer("/apps/pixie").cloned().unwrap_or(json!({}));
    Mouth {
        model: app
            .get("model")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        backend: app
            .get("backend")
            .and_then(|x| x.as_str())
            .unwrap_or("gpu")
            .to_string(),
        ctx: app.get("ctx").and_then(|x| x.as_u64()).unwrap_or(16384) as u32,
    }
}

pub fn model_names() -> Vec<String> {
    let v = read_reg();
    let mut names: Vec<String> = v
        .get("models")
        .and_then(|m| m.as_object())
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    names.sort();
    names
}

/// Text mouths only. Pony / SDXL stay Imp's hop.
pub fn chat_model_names() -> Vec<String> {
    model_names()
        .into_iter()
        .filter(|n| {
            let l = n.to_lowercase();
            !(l.contains("pony")
                || l.contains("sdxl")
                || l.contains("sd_turbo")
                || l.contains("sd-turbo")
                || l.starts_with("sd_")
                || l.contains("text-encoder")
                || l.contains("mmproj")
                || l.contains("kokoro")
                || l.contains("tts"))
        })
        .collect()
}

/// Models the menagerie registry marks as image generators.
pub fn image_model_names() -> Vec<String> {
    let v = read_reg();
    let mut names: Vec<String> = v
        .get("models")
        .and_then(|m| m.as_object())
        .map(|m| {
            m.iter()
                .filter(|(n, x)| {
                    x.get("kind").and_then(|k| k.as_str()) == Some("image")
                        && !n.to_lowercase().contains("text-encoder")
                })
                .map(|(n, _)| n.clone())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Registry path of a model by name, if it exists on disk.
pub fn model_path(name: &str) -> Option<std::path::PathBuf> {
    read_reg()
        .pointer(&format!("/models/{name}/path"))
        .and_then(|x| x.as_str())
        .map(std::path::PathBuf::from)
}

/// Extra registry field on a model (e.g. a qwen-image denoiser's `llm`/`vae`).
pub fn model_field(name: &str, field: &str) -> Option<String> {
    read_reg()
        .pointer(&format!("/models/{name}/{field}"))
        .and_then(|x| x.as_str())
        .map(str::to_string)
}

/// The house's image model: menagerie's pixie `image` slot wins, ui.json is
/// the fallback. Both are kept in sync by the /image picker.
pub fn image_model() -> String {
    let v = read_reg();
    if let Some(s) = v
        .pointer("/apps/pixie/slots/image")
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
    {
        return s.to_string();
    }
    load_ui().map(|p| p.image_model).unwrap_or_default()
}

/// Mirror an image-model choice into menagerie's pixie image slot.
pub fn set_image_slot(name: &str) -> Result<(), String> {
    let men = menagerie_bin();
    run_men(&men, &["set", "pixie", "image", name])
}

pub fn auto_model() -> String {
    load_ui().map(|p| p.auto_model).unwrap_or_default()
}

/// Best-effort model swap on a menagerie app (used for the Auto away model).
pub fn set_app_model(app: &str, model: &str) -> Result<(), String> {
    let men = menagerie_bin();
    run_men(&men, &["set", app, model])
}

pub fn set_pixie_ctx(ctx: u32) {
    let mut v = read_reg();
    if let Some(app) = v.pointer_mut("/apps/pixie") {
        if let Some(obj) = app.as_object_mut() {
            obj.insert("ctx".into(), json!(ctx));
        }
    }
    write_reg(&v);
}

#[allow(dead_code)]
pub fn apply_mouth(model: &str, backend: &str, ctx: u32) -> Result<(), String> {
    apply_mouth_slot("chat", model, backend, ctx)
}

pub fn apply_mouth_slot(slot: &str, model: &str, backend: &str, ctx: u32) -> Result<(), String> {
    if slot == "vision" && !mmproj_ready() {
        return Err("eye is sleeping — no mmproj on disk".into());
    }
    set_pixie_ctx(ctx);
    let men = menagerie_bin();
    if !model.is_empty() {
        if run_men(&men, &["set", "pixie", slot, model]).is_err() {
            run_men(&men, &["set", "pixie", model])?;
        }
    }
    if backend == "gpu" || backend == "cpu" {
        run_men(&men, &["backend", "pixie", backend])?;
    }
    let _ = Command::new(&men).args(["stop", "pixie"]).output();
    run_men(&men, &["ensure", "pixie"])?;
    Ok(())
}

fn menagerie_bin() -> std::path::PathBuf {
    let p = paths::home().join("bin/menagerie");
    if p.is_file() {
        p
    } else {
        std::path::PathBuf::from("menagerie")
    }
}

fn run_men(bin: &std::path::Path, args: &[&str]) -> Result<(), String> {
    let out = Command::new(bin)
        .args(args)
        .output()
        .map_err(|e| format!("menagerie: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        if err.is_empty() {
            Err(format!("menagerie {} failed", args.join(" ")))
        } else {
            Err(err.chars().take(160).collect())
        }
    }
}

fn read_reg() -> Value {
    fs::read_to_string(paths::menagerie_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(json!({}))
}

fn write_reg(v: &Value) {
    let p = paths::menagerie_path();
    if let Some(d) = p.parent() {
        let _ = fs::create_dir_all(d);
    }
    let _ = fs::write(
        p,
        serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string()),
    );
}

pub fn models_dir() -> std::path::PathBuf {
    paths::data_dir().join("models")
}

pub fn mmproj_file() -> Option<std::path::PathBuf> {
    let dir = models_dir();
    let rd = fs::read_dir(&dir).ok()?;
    let mut hits: Vec<std::path::PathBuf> = Vec::new();
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_lowercase();
        if n.contains("mmproj") && n.ends_with(".gguf") && e.path().is_file() {
            if e.metadata().map(|m| m.len()).unwrap_or(0) > 1_000_000 {
                hits.push(e.path());
            }
        }
    }
    hits.sort_by_key(|p| {
        let n = p
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        (!n.contains("f16"), n)
    });
    hits.into_iter().next()
}

pub fn mmproj_ready() -> bool {
    mmproj_file().is_some()
}

pub fn eye_asleep() -> bool {
    !mmproj_ready()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_prefs_sparkle_on() {
        let p = UiPrefs::default();
        assert!(p.sparkle);
        assert!(!p.speak_on);
        assert_eq!(p.speak_kind, "kokoro");
        assert!(!p.auto_on);
        assert!(!p.auto_generic);
        assert!(!p.auto_personal);
        assert!(!p.auto_shop);
        assert!(p.enhance_image);
        assert_eq!(p.art_dir, "~/pixie_art");
        assert_eq!(p.rune, RuneKey::Chat);
    }

    #[test]
    fn malformed_ui_preferences_are_reported() {
        let dir = std::env::temp_dir().join(format!("pixie-prefs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ui.json");
        fs::write(&path, "{").unwrap();
        assert!(load_ui_from(&path).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn chat_models_drop_image_weights() {
        let names = [
            "pony-v6-Q8_0",
            "sdxl-base-1.0-Q8_0",
            "Huihui-Qwen3-8B-abliterated-v2.i1-Q4_K_M",
        ];
        let keep: Vec<_> = names
            .iter()
            .filter(|n| {
                let l = n.to_lowercase();
                !(l.contains("pony")
                    || l.contains("sdxl")
                    || l.contains("sd_turbo")
                    || l.contains("sd-turbo")
                    || l.starts_with("sd_"))
            })
            .copied()
            .collect();
        assert_eq!(keep, ["Huihui-Qwen3-8B-abliterated-v2.i1-Q4_K_M"]);
    }
}
