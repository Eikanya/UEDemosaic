use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::path::Path;
use std::ptr;
use std::time::Instant;

use crate::config::Config;
use crate::logger;
use crate::ue_core::UeContext;

/// Unique key combining object pointer + FName index to prevent GC address-reuse misidentification
type ObjKey = (usize, u32);

pub struct DemosaicEngine {
    pub active: bool,
    /// Whole components hidden via SetHiddenInGame + SetVisibility
    hidden_components: HashSet<ObjKey>,
    /// Multi-material SkinnedMeshComponents where only specific material slots are hidden
    hidden_slots: HashMap<ObjKey, Vec<i32>>,
    /// Components already verified to have no mosaic (skipped between full rescans to cut CPU overhead)
    clean_cache: HashSet<ObjKey>,
    /// Tracked (target_key, is_camera, mat_key) pairs whose PostProcess blendable weight was zeroed
    disabled_blendables: HashSet<(ObjKey, bool, ObjKey)>,
    logged_hits: HashSet<ObjKey>,
    last_full_scan: Option<Instant>,
    last_object_count: usize,
    last_full_scan_ms: f64,
}

impl DemosaicEngine {
    pub fn new(enabled: bool) -> Self {
        Self {
            active: enabled,
            hidden_components: HashSet::new(),
            hidden_slots: HashMap::new(),
            clean_cache: HashSet::new(),
            disabled_blendables: HashSet::new(),
            logged_hits: HashSet::new(),
            last_full_scan: None,
            last_object_count: 0,
            last_full_scan_ms: 0.0,
        }
    }

    fn is_renderable_component_class(cls_name: &str) -> bool {
        cls_name.contains("MeshComponent")
            || cls_name.contains("MosaicComponent")
            || cls_name.contains("DecalComponent")
            || cls_name.contains("NiagaraComponent")
            || cls_name.contains("ParticleSystemComponent")
            || cls_name.contains("PrimitiveComponent")
    }

    fn is_mesh_component_class(cls_name: &str) -> bool {
        cls_name.contains("MeshComponent") || cls_name.contains("MosaicComponent")
    }

    fn is_skinned_mesh_class(cls_name: &str) -> bool {
        cls_name.contains("SkeletalMeshComponent")
            || cls_name.contains("SkinnedMeshComponent")
            || cls_name.contains("PoseableMeshComponent")
            || cls_name.contains("MosaicComponent")
    }

    fn is_material_class(cls_name: &str) -> bool {
        cls_name == "Material"
            || cls_name == "MaterialInstanceConstant"
            || cls_name == "MaterialInstanceDynamic"
    }

    pub unsafe fn tick(&mut self, ue: &UeContext, cfg: &Config, force_full: bool) {
        if !self.active {
            return;
        }

        let total = unsafe { ue.num_objects() };
        let due_for_full = force_full
            || self.last_full_scan.is_none()
            || total != self.last_object_count
            || self
                .last_full_scan
                .map(|t| t.elapsed().as_millis() as u32 >= cfg.full_scan_interval_ms)
                .unwrap_or(true);

        if !due_for_full {
            // Fast path: only re-assert already tracked mosaic targets (sub-millisecond)
            unsafe { self.fast_reassert(ue) };
            return;
        }

        let t0 = Instant::now();
        if force_full || self.clean_cache.len() > 24_576 {
            self.clean_cache.clear();
        }

        let mut live_keys: HashSet<ObjKey> = HashSet::new();
        let mut pp_materials: Vec<(*mut c_void, ObjKey, String)> = Vec::new();
        let mut pp_targets: Vec<(*mut c_void, ObjKey, bool)> = Vec::new();

        for i in 0..total {
            let Some(obj) = (unsafe { ue.get_object_by_index(i) }) else {
                continue;
            };
            if !unsafe { ue.is_live_instance(obj) } {
                continue;
            }
            let Some(cls_name) = (unsafe { ue.get_class_name(obj) }) else {
                continue;
            };

            let obj_addr = obj as usize;
            let name_idx = unsafe { ue.get_object_name_index(obj) };
            let key: ObjKey = (obj_addr, name_idx);

            // Collect PostProcess targets & candidate PP mosaic materials
            if cfg.enable_post_process_demosaic {
                if cls_name == "PostProcessComponent" {
                    pp_targets.push((obj, key, false));
                } else if cls_name.contains("CameraComponent") {
                    pp_targets.push((obj, key, true));
                } else if Self::is_material_class(&cls_name) {
                    if let Some(mname) = unsafe { ue.get_object_name(obj) } {
                        if cfg.looks_like_post_process_material(&mname) {
                            pp_materials.push((obj, key, mname));
                        }
                    }
                }
            }

            if !Self::is_renderable_component_class(&cls_name) {
                continue;
            }

            // Already tracked whole component -> re-assert hidden
            if !force_full && self.hidden_components.contains(&key) {
                live_keys.insert(key);
                unsafe {
                    ue.call_set_hidden_in_game(obj, true, true);
                    ue.call_set_visibility(obj, false, true);
                }
                continue;
            }

            // Already tracked material-slot mesh -> re-assert hidden slots
            if !force_full {
                if let Some(slots) = self.hidden_slots.get(&key) {
                    live_keys.insert(key);
                    for &slot in slots {
                        unsafe { ue.call_show_material_section(obj, slot, false) };
                    }
                    continue;
                }
                if self.clean_cache.contains(&key) {
                    continue;
                }
            }

            let obj_name = unsafe { ue.get_object_name(obj) }.unwrap_or_default();

            // Case 1: Dedicated mosaic component (name or class itself matches)
            let dedicated_reason = if cfg.matches_mosaic(&obj_name) {
                Some(format!("CompName={obj_name}"))
            } else if cfg.matches_mosaic(&cls_name) {
                Some(format!("ClassName={cls_name}"))
            } else {
                None
            };

            if let Some(reason) = dedicated_reason {
                unsafe {
                    ue.call_set_hidden_in_game(obj, true, true);
                    ue.call_set_visibility(obj, false, true);
                    if Self::is_mesh_component_class(&cls_name) {
                        ue.call_set_overlay_material(obj, ptr::null_mut());
                    }
                }
                live_keys.insert(key);
                self.hidden_components.insert(key);
                if self.logged_hits.insert(key) {
                    let outer_name = unsafe {
                        ue.get_object_outer(obj)
                            .and_then(|o| ue.get_object_name(o))
                            .unwrap_or_else(|| "<None>".into())
                    };
                    logger::log(&format!(
                        "[HIDE-COMP] 0x{obj_addr:016X} {obj_name} ({cls_name}) Outer={outer_name} Reason={reason}"
                    ));
                }
                continue;
            }

            // Case 2: Inspect material slots
            let mut matched_any = false;
            if Self::is_mesh_component_class(&cls_name) {
                let num_mats = unsafe { ue.call_get_num_materials(obj) };
                if num_mats > 0 && num_mats <= 32 {
                    let mut matched_slots: Vec<(i32, String)> = Vec::new();
                    let mut non_mosaic_slots = 0i32;

                    for slot in 0..num_mats {
                        if let Some(mat) = unsafe { ue.call_get_material(obj, slot) } {
                            if let Some(mat_name) = unsafe { ue.get_object_name(mat) } {
                                if cfg.matches_mosaic(&mat_name) {
                                    matched_slots.push((slot, mat_name));
                                } else {
                                    non_mosaic_slots += 1;
                                }
                            }
                        }
                    }

                    if !matched_slots.is_empty() {
                        matched_any = true;
                        if non_mosaic_slots == 0 {
                            unsafe {
                                ue.call_set_hidden_in_game(obj, true, true);
                                ue.call_set_visibility(obj, false, true);
                            }
                            live_keys.insert(key);
                            self.hidden_components.insert(key);
                            if self.logged_hits.insert(key) {
                                let outer_name = unsafe {
                                    ue.get_object_outer(obj)
                                        .and_then(|o| ue.get_object_name(o))
                                        .unwrap_or_else(|| "<None>".into())
                                };
                                let desc: Vec<String> =
                                    matched_slots.iter().map(|(s, n)| format!("[{s}]{n}")).collect();
                                logger::log(&format!(
                                    "[HIDE-COMP] 0x{obj_addr:016X} {obj_name} ({cls_name}) Outer={outer_name} PureMosaicMats={}",
                                    desc.join(",")
                                ));
                            }
                        } else if Self::is_skinned_mesh_class(&cls_name) && !ue.funcs.show_material_section.is_null() {
                            let mut slot_ids = Vec::with_capacity(matched_slots.len());
                            for &(slot, _) in &matched_slots {
                                unsafe { ue.call_show_material_section(obj, slot, false) };
                                slot_ids.push(slot);
                            }
                            live_keys.insert(key);
                            self.hidden_slots.insert(key, slot_ids);
                            if self.logged_hits.insert(key) {
                                let outer_name = unsafe {
                                    ue.get_object_outer(obj)
                                        .and_then(|o| ue.get_object_name(o))
                                        .unwrap_or_else(|| "<None>".into())
                                };
                                let desc: Vec<String> =
                                    matched_slots.iter().map(|(s, n)| format!("[{s}]{n}")).collect();
                                logger::log(&format!(
                                    "[HIDE-SLOT] 0x{obj_addr:016X} {obj_name} ({cls_name}) Outer={outer_name} Slots={} (kept {non_mosaic_slots} body slots)",
                                    desc.join(",")
                                ));
                            }
                        }
                    }
                }
            }

            if !matched_any {
                self.clean_cache.insert(key);
            }
        }

        // Case 3: Zero weight of discovered PostProcess mosaic materials on active PostProcess / Camera components
        if cfg.enable_post_process_demosaic && !pp_materials.is_empty() && !pp_targets.is_empty() {
            for &(target_ptr, target_key, is_cam) in &pp_targets {
                for &(mat_ptr, mat_key, ref mat_name) in &pp_materials {
                    let bkey = (target_key, is_cam, mat_key);
                    unsafe { ue.call_add_or_update_blendable(target_ptr, is_cam, mat_ptr, 0.0) };
                    if self.disabled_blendables.insert(bkey) {
                        logger::log(&format!(
                            "[HIDE-PP] Zeroed PostProcess blendable {mat_name} on 0x{:016X} (cam={is_cam})",
                            target_key.0
                        ));
                    }
                }
            }
        }

        // Prune GC'd objects from tracking sets
        self.hidden_components.retain(|k| live_keys.contains(k));
        self.hidden_slots.retain(|k, _| live_keys.contains(k));
        self.logged_hits.retain(|k| live_keys.contains(k));

        self.last_object_count = total;
        self.last_full_scan = Some(Instant::now());
        self.last_full_scan_ms = t0.elapsed().as_secs_f64() * 1000.0;
    }

    unsafe fn fast_reassert(&self, ue: &UeContext) {
        if self.hidden_components.is_empty() && self.hidden_slots.is_empty() {
            return;
        }
        // Re-validate pointers via live object scan only for tracked keys
        let total = unsafe { ue.num_objects() };
        let mut remaining = self.hidden_components.len() + self.hidden_slots.len();
        for i in 0..total {
            if remaining == 0 {
                break;
            }
            let Some(obj) = (unsafe { ue.get_object_by_index(i) }) else {
                continue;
            };
            let key = (obj as usize, unsafe { ue.get_object_name_index(obj) });
            if self.hidden_components.contains(&key) {
                remaining -= 1;
                if unsafe { ue.is_live_instance(obj) } {
                    unsafe {
                        ue.call_set_hidden_in_game(obj, true, true);
                        ue.call_set_visibility(obj, false, true);
                    }
                }
            } else if let Some(slots) = self.hidden_slots.get(&key) {
                remaining -= 1;
                if unsafe { ue.is_live_instance(obj) } {
                    for &slot in slots {
                        unsafe { ue.call_show_material_section(obj, slot, false) };
                    }
                }
            }
        }
    }

    pub unsafe fn toggle(&mut self, ue: &UeContext, cfg: &Config) {
        self.active = !self.active;
        if !self.active {
            let total = unsafe { ue.num_objects() };
            let mut restored_comps = 0usize;
            let mut restored_slots = 0usize;
            for i in 0..total {
                let Some(obj) = (unsafe { ue.get_object_by_index(i) }) else {
                    continue;
                };
                if !unsafe { ue.is_live_instance(obj) } {
                    continue;
                }
                let key = (obj as usize, unsafe { ue.get_object_name_index(obj) });
                if self.hidden_components.contains(&key) {
                    unsafe {
                        ue.call_set_hidden_in_game(obj, false, true);
                        ue.call_set_visibility(obj, true, true);
                    }
                    restored_comps += 1;
                } else if let Some(slots) = self.hidden_slots.get(&key) {
                    for &slot in slots {
                        unsafe { ue.call_show_material_section(obj, slot, true) };
                        restored_slots += 1;
                    }
                }
            }
            logger::log(&format!(
                "[HOTKEY F7] Demosaic PAUSED (restored {restored_comps} components, {restored_slots} material slots)"
            ));
        } else {
            logger::log("[HOTKEY F7] Demosaic RESUMED -> forcing rescan");
            unsafe { self.tick(ue, cfg, true) };
        }
    }

    pub unsafe fn force_rescan(&mut self, ue: &UeContext, cfg: &Config) {
        self.logged_hits.clear();
        self.clean_cache.clear();
        self.disabled_blendables.clear();
        logger::log("[HOTKEY F10] Force full rescan triggered");
        unsafe { self.tick(ue, cfg, true) };
    }

    pub unsafe fn dump_diagnostic_report(&self, ue: &UeContext, cfg: &Config, dir: &Path, patched_cvars: &[String]) {
        let mut out = String::new();
        out.push_str("=== UEDemosaic v1.0.0 Diagnostic Report ===\r\n");
        out.push_str(&format!("Engine: {}\r\n", ue.ue_version));
        out.push_str(&format!("Active: {}\r\n", self.active));
        out.push_str(&format!("Last Full Scan: {:.2} ms (Clean Cache: {} entries)\r\n", self.last_full_scan_ms, self.clean_cache.len()));
        out.push_str(&format!("Tracked Hidden Whole Components: {}\r\n", self.hidden_components.len()));
        out.push_str(&format!("Tracked Hidden Material-Slot Meshes: {}\r\n", self.hidden_slots.len()));
        out.push_str(&format!("Zeroed PostProcess Blendables: {}\r\n", self.disabled_blendables.len()));
        out.push_str(&format!("Keywords: {}\r\n", cfg.keywords.join(", ")));
        out.push_str(&format!("ExcludeKeywords: {}\r\n", cfg.exclude_keywords.join(", ")));
        out.push_str(&format!("Auto-Patched CVars ({}):\r\n", patched_cvars.len()));
        for c in patched_cvars {
            out.push_str(&format!("  - {c}\r\n"));
        }

        let total = unsafe { ue.num_objects() };
        out.push_str(&format!("\r\nTotal UObjects: {total}\r\n"));

        let mut suspect_comps = Vec::new();
        let mut suspect_mats: HashMap<String, usize> = HashMap::new();
        let mut standalone_mats: Vec<String> = Vec::new();
        let mut post_process = Vec::new();

        for i in 0..total {
            let Some(obj) = (unsafe { ue.get_object_by_index(i) }) else {
                continue;
            };
            if !unsafe { ue.is_live_instance(obj) } {
                continue;
            }
            let Some(cls_name) = (unsafe { ue.get_class_name(obj) }) else {
                continue;
            };
            let obj_name = unsafe { ue.get_object_name(obj) }.unwrap_or_default();
            let key = (obj as usize, unsafe { ue.get_object_name_index(obj) });
            let lower_obj = obj_name.to_ascii_lowercase();
            let lower_cls = cls_name.to_ascii_lowercase();

            if cls_name.contains("PostProcess") || cls_name.contains("CameraComponent") {
                let outer = unsafe {
                    ue.get_object_outer(obj)
                        .and_then(|o| ue.get_object_name(o))
                        .unwrap_or_default()
                };
                post_process.push(format!("  0x{:016X} {obj_name} ({cls_name}) Outer={outer}", obj as usize));
            }

            if Self::is_material_class(&cls_name)
                && (cfg.matches_mosaic(&obj_name)
                    || lower_obj.contains("mosaic")
                    || lower_obj.contains("censor")
                    || lower_obj.contains("pixel")
                    || lower_obj.contains("bokashi"))
            {
                standalone_mats.push(format!("  0x{:016X} {obj_name} ({cls_name})", obj as usize));
            }

            if Self::is_renderable_component_class(&cls_name) {
                let mut mats_desc = Vec::new();
                let mut has_interesting_mat = false;
                if Self::is_mesh_component_class(&cls_name) {
                    let n = unsafe { ue.call_get_num_materials(obj) };
                    if n > 0 && n <= 32 {
                        for slot in 0..n {
                            if let Some(m) = unsafe { ue.call_get_material(obj, slot) } {
                                if let Some(mn) = unsafe { ue.get_object_name(m) } {
                                    let lmn = mn.to_ascii_lowercase();
                                    if cfg.matches_mosaic(&mn)
                                        || lmn.contains("mosaic")
                                        || lmn.contains("censor")
                                        || lmn.contains("blur")
                                        || lmn.contains("pixel")
                                    {
                                        has_interesting_mat = true;
                                        *suspect_mats.entry(mn.clone()).or_insert(0) += 1;
                                    }
                                    mats_desc.push(format!("[{slot}]{mn}"));
                                }
                            }
                        }
                    }
                }

                let is_whole_hidden = self.hidden_components.contains(&key);
                let is_slot_hidden = self.hidden_slots.contains_key(&key);
                let interesting = is_whole_hidden
                    || is_slot_hidden
                    || cfg.matches_mosaic(&obj_name)
                    || cfg.matches_mosaic(&cls_name)
                    || lower_obj.contains("mosaic")
                    || lower_obj.contains("censor")
                    || lower_cls.contains("mosaic")
                    || has_interesting_mat;

                if interesting {
                    let outer = unsafe {
                        ue.get_object_outer(obj)
                            .and_then(|o| ue.get_object_name(o))
                            .unwrap_or_default()
                    };
                    let tag = if is_whole_hidden {
                        "HIDDEN-COMP"
                    } else if is_slot_hidden {
                        "HIDDEN-SLOT"
                    } else {
                        "CANDIDATE"
                    };
                    suspect_comps.push(format!(
                        "  [{tag}] 0x{:016X} {obj_name} ({cls_name}) Outer={outer} Mats={}",
                        obj as usize,
                        mats_desc.join(", ")
                    ));
                }
            }
        }

        out.push_str(&format!("\r\n=== Suspect / Hidden Components ({}) ===\r\n", suspect_comps.len()));
        for line in suspect_comps.iter().take(200) {
            out.push_str(line);
            out.push_str("\r\n");
        }

        out.push_str(&format!("\r\n=== Suspect Materials on Meshes ({}) ===\r\n", suspect_mats.len()));
        for (m, cnt) in &suspect_mats {
            out.push_str(&format!("  {m} (used {cnt}x)\r\n"));
        }

        out.push_str(&format!("\r\n=== Loaded Suspect Material Assets ({}) ===\r\n", standalone_mats.len()));
        for line in standalone_mats.iter().take(100) {
            out.push_str(line);
            out.push_str("\r\n");
        }

        out.push_str(&format!("\r\n=== PostProcess / Camera Objects ({}) ===\r\n", post_process.len()));
        for line in post_process.iter().take(60) {
            out.push_str(line);
            out.push_str("\r\n");
        }

        if let Some(p) = logger::write_report(dir, &out) {
            logger::log(&format!("[HOTKEY F8] Diagnostic report written to {}", p.display()));
        }
    }
}
