use std::ffi::c_void;
use std::ptr;

use crate::logger;
use crate::pe_scan::ScanResults;

// Standard UObject flags (consistent across UE 4.26 - UE 5.8)
pub const RF_CLASS_DEFAULT_OBJECT: u32 = 0x0000_0010;
pub const RF_ARCHETYPE_OBJECT: u32 = 0x0000_0020;
pub const RF_BEGIN_DESTROYED: u32 = 0x0000_8000;
pub const RF_FINISH_DESTROYED: u32 = 0x0001_0000;

const SKIP_FLAGS: u32 = RF_CLASS_DEFAULT_OBJECT | RF_ARCHETYPE_OBJECT | RF_BEGIN_DESTROYED | RF_FINISH_DESTROYED;

pub type ProcessEventFn = unsafe extern "C" fn(this: *mut c_void, func: *mut c_void, params: *mut c_void);

#[inline]
pub fn is_valid_ptr(p: usize) -> bool {
    p >= 0x10000 && p < 0x0000_7FFF_FFFF_FFFF && (p & 7) == 0
}

#[derive(Default)]
pub struct CachedFunctions {
    pub set_visibility: *mut c_void,
    pub set_hidden_in_game: *mut c_void,
    pub get_num_materials: *mut c_void,
    pub get_material: *mut c_void,
    pub set_overlay_material: *mut c_void,
    pub show_material_section: *mut c_void,
    pub pp_comp_add_or_update_blendable: *mut c_void,
    pub cam_add_or_update_blendable: *mut c_void,
}

pub struct UeContext {
    pub ue_version: String,
    pub gnames_blocks_ptr: usize,
    pub gobjects_ptr: usize,
    pub num_elements_off: usize,
    pub item_obj_off: usize,
    pub process_event: ProcessEventFn,
    pub funcs: CachedFunctions,
}

unsafe impl Send for UeContext {}

impl UeContext {
    pub unsafe fn try_init(scan: &ScanResults) -> Option<Self> {
        let gobjects_ptr = scan.gobjects_addr?;
        let pe_addr = scan.process_event_addr?;

        if !is_valid_ptr(gobjects_ptr) {
            return None;
        }
        let objects_chunks = unsafe { ptr::read_unaligned(gobjects_ptr as *const usize) };
        if !is_valid_ptr(objects_chunks) {
            return None;
        }
        let chunk0 = unsafe { ptr::read_unaligned(objects_chunks as *const usize) };
        if !is_valid_ptr(chunk0) {
            return None;
        }

        // Auto-detect NumElements offset:
        //   UE 4.26 - UE 5.4: +0x10 MaxElements, +0x14 NumElements
        //   UE 5.5+ / UE 5.8: +0x08 NumElements
        let mut num_elements_off = None;
        let mut num_elements = 0i32;
        let max_old = unsafe { ptr::read_unaligned((gobjects_ptr + 0x10) as *const i32) };
        let num_old = unsafe { ptr::read_unaligned((gobjects_ptr + 0x14) as *const i32) };
        if num_old >= 1000 && num_old <= 8_000_000 && max_old >= num_old {
            num_elements_off = Some(0x14);
            num_elements = num_old;
        } else {
            for &off in &[0x08usize, 0x0C, 0x10, 0x14, 0x18] {
                let n = unsafe { ptr::read_unaligned((gobjects_ptr + off) as *const i32) };
                if n >= 1000 && n <= 8_000_000 {
                    num_elements_off = Some(off);
                    num_elements = n;
                    break;
                }
            }
        }
        let num_elements_off = num_elements_off?;

        // Validate FNamePool by locating Blocks array where entry(0) == "None"
        let mut verified_blocks: Option<usize> = None;
        for &(cand, _votes) in scan.gnames_candidates.iter().take(8) {
            if !is_valid_ptr(cand) {
                continue;
            }
            for blk_off in (0x08..=0x40).step_by(8) {
                let b0 = unsafe { ptr::read_unaligned((cand + blk_off) as *const usize) };
                if !is_valid_ptr(b0) {
                    continue;
                }
                if let Some(s) = unsafe { read_fname_from_blocks(cand + blk_off, 0) } {
                    if s == "None" {
                        verified_blocks = Some(cand + blk_off);
                        logger::log(&format!(
                            "[UE] Verified FNamePool @ 0x{cand:016X} (Blocks offset +0x{blk_off:X}, entry[0]=\"None\")"
                        ));
                        break;
                    }
                }
            }
            if verified_blocks.is_some() {
                break;
            }
        }

        let gnames_blocks_ptr = verified_blocks?;

        // Auto-detect FUObjectItem::Object offset (+0x00 on UE 4.26-5.4, +0x08 on UE 5.5+/5.8)
        let mut item_obj_off = None;
        for &off in &[0x00usize, 0x08, 0x10] {
            let mut valid_hits = 0usize;
            for idx in 0..16usize {
                let cand_obj = unsafe { ptr::read_unaligned((chunk0 + idx * 0x18 + off) as *const usize) };
                if !is_valid_ptr(cand_obj) {
                    continue;
                }
                let cls = unsafe { ptr::read_unaligned((cand_obj + 0x10) as *const usize) };
                let name_idx = unsafe { ptr::read_unaligned((cand_obj + 0x18) as *const u32) };
                if is_valid_ptr(cls) {
                    if let Some(name) = unsafe { read_fname_from_blocks(gnames_blocks_ptr, name_idx) } {
                        if !name.is_empty() && name.bytes().all(|b| b.is_ascii_graphic() || b == b' ') {
                            valid_hits += 1;
                        }
                    }
                }
            }
            if valid_hits >= 4 {
                item_obj_off = Some(off);
                break;
            }
        }
        let item_obj_off = item_obj_off?;

        let process_event: ProcessEventFn = unsafe { std::mem::transmute(pe_addr) };

        let mut ctx = Self {
            ue_version: scan.ue_version.clone(),
            gnames_blocks_ptr,
            gobjects_ptr,
            num_elements_off,
            item_obj_off,
            process_event,
            funcs: CachedFunctions::default(),
        };

        unsafe { ctx.resolve_core_functions() };

        logger::log(&format!(
            "[UE] Ready: {} | GObjects=0x{:016X} (Num={}, NumOff=+0x{:X}, ItemObjOff=+0x{:X}) | ProcessEvent=0x{:016X}",
            ctx.ue_version, gobjects_ptr, num_elements, num_elements_off, item_obj_off, pe_addr
        ));
        logger::log(&format!(
            "[UE] UFunctions: SetVis={:p} SetHidden={:p} GetNumMat={:p} GetMat={:p} ShowSec={:p} SetOverlay={:p} PPBlend={:p} CamBlend={:p}",
            ctx.funcs.set_visibility,
            ctx.funcs.set_hidden_in_game,
            ctx.funcs.get_num_materials,
            ctx.funcs.get_material,
            ctx.funcs.show_material_section,
            ctx.funcs.set_overlay_material,
            ctx.funcs.pp_comp_add_or_update_blendable,
            ctx.funcs.cam_add_or_update_blendable
        ));

        Some(ctx)
    }

    pub unsafe fn num_objects(&self) -> usize {
        let n = unsafe { ptr::read_unaligned((self.gobjects_ptr + self.num_elements_off) as *const i32) };
        if n <= 0 { 0 } else { (n as usize).min(4_000_000) }
    }

    pub unsafe fn get_object_by_index(&self, index: usize) -> Option<*mut c_void> {
        let total = unsafe { self.num_objects() };
        if index >= total {
            return None;
        }
        let chunks = unsafe { ptr::read_unaligned(self.gobjects_ptr as *const usize) };
        if !is_valid_ptr(chunks) {
            return None;
        }
        let chunk_idx = index >> 16;
        let chunk_ptr = unsafe { ptr::read_unaligned((chunks + chunk_idx * 8) as *const usize) };
        if !is_valid_ptr(chunk_ptr) {
            return None;
        }
        let within = index & 0xFFFF;
        let obj = unsafe { ptr::read_unaligned((chunk_ptr + within * 0x18 + self.item_obj_off) as *const usize) };
        if !is_valid_ptr(obj) {
            return None;
        }
        Some(obj as *mut c_void)
    }

    pub unsafe fn get_object_flags(&self, obj: *mut c_void) -> u32 {
        unsafe { ptr::read_unaligned((obj as usize + 0x08) as *const u32) }
    }

    pub unsafe fn is_live_instance(&self, obj: *mut c_void) -> bool {
        if !is_valid_ptr(obj as usize) {
            return false;
        }
        let flags = unsafe { self.get_object_flags(obj) };
        (flags & SKIP_FLAGS) == 0
    }

    pub unsafe fn get_object_class(&self, obj: *mut c_void) -> Option<*mut c_void> {
        let cls = unsafe { ptr::read_unaligned((obj as usize + 0x10) as *const usize) };
        if is_valid_ptr(cls) { Some(cls as *mut c_void) } else { None }
    }

    pub unsafe fn get_object_outer(&self, obj: *mut c_void) -> Option<*mut c_void> {
        let outer = unsafe { ptr::read_unaligned((obj as usize + 0x20) as *const usize) };
        if is_valid_ptr(outer) { Some(outer as *mut c_void) } else { None }
    }

    pub unsafe fn get_object_name_index(&self, obj: *mut c_void) -> u32 {
        if !is_valid_ptr(obj as usize) {
            return 0;
        }
        unsafe { ptr::read_unaligned((obj as usize + 0x18) as *const u32) }
    }

    pub unsafe fn get_object_name(&self, obj: *mut c_void) -> Option<String> {
        if !is_valid_ptr(obj as usize) {
            return None;
        }
        let name_idx = unsafe { self.get_object_name_index(obj) };
        unsafe { read_fname_from_blocks(self.gnames_blocks_ptr, name_idx) }
    }

    pub unsafe fn get_class_name(&self, obj: *mut c_void) -> Option<String> {
        let cls = unsafe { self.get_object_class(obj) }?;
        unsafe { self.get_object_name(cls) }
    }

    pub unsafe fn resolve_core_functions(&mut self) {
        let total = unsafe { self.num_objects() };
        for i in 0..total {
            let Some(obj) = (unsafe { self.get_object_by_index(i) }) else {
                continue;
            };
            let Some(cls_name) = (unsafe { self.get_class_name(obj) }) else {
                continue;
            };
            if cls_name != "Function" {
                continue;
            }
            let Some(fn_name) = (unsafe { self.get_object_name(obj) }) else {
                continue;
            };
            let outer_name = unsafe {
                self.get_object_outer(obj)
                    .and_then(|o| self.get_object_name(o))
                    .unwrap_or_default()
            };

            match (outer_name.as_str(), fn_name.as_str()) {
                ("SceneComponent", "SetVisibility") => self.funcs.set_visibility = obj,
                ("SceneComponent", "SetHiddenInGame") => self.funcs.set_hidden_in_game = obj,
                ("PrimitiveComponent", "GetNumMaterials") => self.funcs.get_num_materials = obj,
                ("PrimitiveComponent", "GetMaterial") => self.funcs.get_material = obj,
                ("MeshComponent", "SetOverlayMaterial") => self.funcs.set_overlay_material = obj,
                ("SkinnedMeshComponent", "ShowMaterialSection") => self.funcs.show_material_section = obj,
                ("PostProcessComponent", "AddOrUpdateBlendable") => self.funcs.pp_comp_add_or_update_blendable = obj,
                ("CameraComponent", "AddOrUpdateBlendable") => self.funcs.cam_add_or_update_blendable = obj,
                _ => {}
            }
        }
    }

    pub unsafe fn call_set_visibility(&self, comp: *mut c_void, visible: bool, propagate: bool) {
        if self.funcs.set_visibility.is_null() || !is_valid_ptr(comp as usize) {
            return;
        }
        #[repr(C)]
        struct Params {
            b_new_visibility: u8,
            b_propagate_to_children: u8,
        }
        let mut p = Params {
            b_new_visibility: if visible { 1 } else { 0 },
            b_propagate_to_children: if propagate { 1 } else { 0 },
        };
        unsafe { (self.process_event)(comp, self.funcs.set_visibility, &mut p as *mut _ as *mut c_void) };
    }

    pub unsafe fn call_set_hidden_in_game(&self, comp: *mut c_void, hidden: bool, propagate: bool) {
        if self.funcs.set_hidden_in_game.is_null() || !is_valid_ptr(comp as usize) {
            return;
        }
        #[repr(C)]
        struct Params {
            new_hidden: u8,
            b_propagate_to_children: u8,
        }
        let mut p = Params {
            new_hidden: if hidden { 1 } else { 0 },
            b_propagate_to_children: if propagate { 1 } else { 0 },
        };
        unsafe { (self.process_event)(comp, self.funcs.set_hidden_in_game, &mut p as *mut _ as *mut c_void) };
    }

    pub unsafe fn call_get_num_materials(&self, comp: *mut c_void) -> i32 {
        if self.funcs.get_num_materials.is_null() || !is_valid_ptr(comp as usize) {
            return 0;
        }
        #[repr(C)]
        struct Params {
            ret: i32,
        }
        let mut p = Params { ret: 0 };
        unsafe { (self.process_event)(comp, self.funcs.get_num_materials, &mut p as *mut _ as *mut c_void) };
        p.ret
    }

    pub unsafe fn call_get_material(&self, comp: *mut c_void, idx: i32) -> Option<*mut c_void> {
        if self.funcs.get_material.is_null() || !is_valid_ptr(comp as usize) {
            return None;
        }
        #[repr(C)]
        struct Params {
            element_index: i32,
            _pad: i32,
            ret: *mut c_void,
        }
        let mut p = Params {
            element_index: idx,
            _pad: 0,
            ret: ptr::null_mut(),
        };
        unsafe { (self.process_event)(comp, self.funcs.get_material, &mut p as *mut _ as *mut c_void) };
        if is_valid_ptr(p.ret as usize) { Some(p.ret) } else { None }
    }

    pub unsafe fn call_set_overlay_material(&self, comp: *mut c_void, mat: *mut c_void) {
        if self.funcs.set_overlay_material.is_null() || !is_valid_ptr(comp as usize) {
            return;
        }
        #[repr(C)]
        struct Params {
            new_overlay_material: *mut c_void,
        }
        let mut p = Params {
            new_overlay_material: mat,
        };
        unsafe { (self.process_event)(comp, self.funcs.set_overlay_material, &mut p as *mut _ as *mut c_void) };
    }

    pub unsafe fn call_show_material_section(&self, comp: *mut c_void, material_id: i32, show: bool) {
        if self.funcs.show_material_section.is_null() || !is_valid_ptr(comp as usize) {
            return;
        }
        #[repr(C)]
        struct Params {
            material_id: i32,
            section_index: i32,
            b_show: u8,
            _pad: [u8; 3],
            lod_index: i32,
        }
        for lod in 0..4 {
            let mut p = Params {
                material_id,
                section_index: -1,
                b_show: if show { 1 } else { 0 },
                _pad: [0; 3],
                lod_index: lod,
            };
            unsafe { (self.process_event)(comp, self.funcs.show_material_section, &mut p as *mut _ as *mut c_void) };
        }
    }

    pub unsafe fn call_add_or_update_blendable(&self, target: *mut c_void, is_camera: bool, mat: *mut c_void, weight: f32) {
        let ufunc = if is_camera {
            self.funcs.cam_add_or_update_blendable
        } else {
            self.funcs.pp_comp_add_or_update_blendable
        };
        if ufunc.is_null() || !is_valid_ptr(target as usize) || !is_valid_ptr(mat as usize) {
            return;
        }
        #[repr(C)]
        struct Params {
            blendable_obj: *mut c_void,
            blendable_iface: *mut c_void,
            in_weight: f32,
            _pad: u32,
        }
        let mut p = Params {
            blendable_obj: mat,
            blendable_iface: ptr::null_mut(),
            in_weight: weight,
            _pad: 0,
        };
        unsafe { (self.process_event)(target, ufunc, &mut p as *mut _ as *mut c_void) };
    }
}

unsafe fn read_fname_from_blocks(blocks_ptr: usize, comparison_index: u32) -> Option<String> {
    let block_idx = (comparison_index >> 16) as usize;
    let offset = ((comparison_index & 0xFFFF) as usize) * 2;
    if block_idx >= 8192 {
        return None;
    }
    let block = unsafe { ptr::read_unaligned((blocks_ptr + block_idx * 8) as *const usize) };
    if !is_valid_ptr(block) {
        return None;
    }
    let entry_addr = block + offset;
    let header = unsafe { ptr::read_unaligned(entry_addr as *const u16) };
    let is_wide = (header & 1) != 0;
    let len = ((header >> 6) & 0x3FF) as usize;
    if len == 0 || len > 256 {
        return None;
    }
    if !is_wide {
        let slice = unsafe { std::slice::from_raw_parts((entry_addr + 2) as *const u8, len) };
        Some(String::from_utf8_lossy(slice).into_owned())
    } else {
        let slice = unsafe { std::slice::from_raw_parts((entry_addr + 2) as *const u16, len) };
        Some(String::from_utf16_lossy(slice))
    }
}
