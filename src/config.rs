use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Config {
    pub enabled: bool,
    pub scan_interval_ms: u32,
    pub full_scan_interval_ms: u32,
    pub initial_delay_ms: u32,
    pub enable_log: bool,
    pub keywords: Vec<String>,
    pub exclude_keywords: Vec<String>,
    pub enable_post_process_demosaic: bool,
    pub auto_disable_mosaic_cvars: bool,
    pub toggle_vk: u32,
    pub dump_report_vk: u32,
    pub reload_config_vk: u32,
    pub rescan_vk: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            scan_interval_ms: 500,
            full_scan_interval_ms: 2500,
            initial_delay_ms: 2500,
            enable_log: true,
            keywords: vec![
                "mosaic".into(),
                "moza".into(),
                "censor".into(),
                "bokashi".into(),
                "pixelate".into(),
                "mod_mosaic".into(),
                "m_mos".into(),
                "mi_mos".into(),
                "mt_mos".into(),
                "sk_mos".into(),
            ],
            exclude_keywords: vec![
                "demosaic".into(),
                "ui_".into(),
                "wbp_".into(),
                "icon".into(),
                "glass".into(),
                "rain".into(),
                "incense".into(),
                "menu".into(),
                "widget".into(),
                "hud".into(),
                "thumbnail".into(),
                "preview".into(),
                "water".into(),
            ],
            enable_post_process_demosaic: true,
            auto_disable_mosaic_cvars: true,
            toggle_vk: 0x76,        // F7
            dump_report_vk: 0x77,   // F8
            reload_config_vk: 0x78, // F9
            rescan_vk: 0x79,        // F10
        }
    }
}

const DEFAULT_INI_TEMPLATE: &str = include_str!("../UEDemosaic.ini");

impl Config {
    pub fn load_from_dir(dir: &Path) -> Self {
        let mut cfg = Self::default();
        let path = dir.join("UEDemosaic.ini");
        if !path.exists() {
            let _ = fs::write(&path, DEFAULT_INI_TEMPLATE);
        }
        let Ok(text) = fs::read_to_string(&path) else {
            return cfg;
        };

        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') || line.starts_with('[') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();

            match key.as_str() {
                "enabled" => cfg.enabled = parse_bool(val, cfg.enabled),
                "scanintervalms" => {
                    cfg.scan_interval_ms = val.parse::<u32>().unwrap_or(cfg.scan_interval_ms).clamp(150, 10000);
                }
                "fullscanintervalms" => {
                    cfg.full_scan_interval_ms = val
                        .parse::<u32>()
                        .unwrap_or(cfg.full_scan_interval_ms)
                        .clamp(500, 30000);
                }
                "initialdelayms" => {
                    cfg.initial_delay_ms = val.parse::<u32>().unwrap_or(cfg.initial_delay_ms).clamp(500, 30000);
                }
                "enablelog" => cfg.enable_log = parse_bool(val, cfg.enable_log),
                "keywords" => {
                    let list = parse_csv(val);
                    if !list.is_empty() {
                        cfg.keywords = list;
                    }
                }
                "excludekeywords" => {
                    cfg.exclude_keywords = parse_csv(val);
                }
                "enablepostprocessdemosaic" => {
                    cfg.enable_post_process_demosaic = parse_bool(val, cfg.enable_post_process_demosaic);
                }
                "autodisablemosaiccvars" => {
                    cfg.auto_disable_mosaic_cvars = parse_bool(val, cfg.auto_disable_mosaic_cvars);
                }
                "togglekey" => cfg.toggle_vk = parse_vk(val, cfg.toggle_vk),
                "dumpreportkey" => cfg.dump_report_vk = parse_vk(val, cfg.dump_report_vk),
                "reloadconfigkey" => cfg.reload_config_vk = parse_vk(val, cfg.reload_config_vk),
                "rescandkey" | "rescankey" => cfg.rescan_vk = parse_vk(val, cfg.rescan_vk),
                _ => {}
            }
        }
        cfg
    }

    pub fn matches_mosaic(&self, name: &str) -> bool {
        if name.is_empty() {
            return false;
        }
        let lower = name.to_ascii_lowercase();
        if self.exclude_keywords.iter().any(|ex| !ex.is_empty() && lower.contains(ex)) {
            return false;
        }
        self.keywords.iter().any(|kw| !kw.is_empty() && lower.contains(kw))
    }

    pub fn looks_like_post_process_material(&self, name: &str) -> bool {
        if !self.matches_mosaic(name) {
            return false;
        }
        let lower = name.to_ascii_lowercase();
        lower.contains("pp_") || lower.contains("_pp") || lower.contains("ppm_") || lower.contains("post")
    }
}

fn parse_bool(s: &str, default: bool) -> bool {
    match s.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => true,
        "0" | "false" | "no" | "off" => false,
        _ => default,
    }
}

fn parse_csv(s: &str) -> Vec<String> {
    s.split(',')
        .map(|part| part.trim().to_ascii_lowercase())
        .filter(|part| !part.is_empty())
        .collect()
}

fn parse_vk(s: &str, default: u32) -> u32 {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).unwrap_or(default)
    } else {
        t.parse::<u32>().unwrap_or(default)
    }
}
