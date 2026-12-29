use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr;

type BOOL = i32;
type DWORD = u32;
type HANDLE = *mut c_void;
type LPVOID = *mut c_void;
type LPCVOID = *const c_void;

const PAGE_EXECUTE_READWRITE: DWORD = 0x40;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn VirtualProtect(lpAddress: LPVOID, dwSize: usize, flNewProtect: DWORD, lpflOldProtect: *mut DWORD) -> BOOL;
    fn FlushInstructionCache(hProcess: HANDLE, lpBaseAddress: LPCVOID, dwSize: usize) -> BOOL;
    fn GetCurrentProcess() -> HANDLE;
}

#[derive(Clone, Copy, Debug)]
pub struct Section {
    pub start: usize,
    pub size: usize,
}

#[derive(Debug)]
pub struct ScanResults {
    pub ue_version: String,
    pub gnames_candidates: Vec<(usize, usize)>,
    pub gobjects_addr: Option<usize>,
    pub process_event_addr: Option<usize>,
}

pub unsafe fn find_section(base: usize, name: &[u8]) -> Option<Section> {
    if base == 0 {
        return None;
    }
    let dos_magic = unsafe { ptr::read_unaligned(base as *const u16) };
    if dos_magic != 0x5A4D {
        return None;
    }
    let pe_off = unsafe { ptr::read_unaligned((base + 0x3C) as *const u32) } as usize;
    let pe_sig = unsafe { ptr::read_unaligned((base + pe_off) as *const u32) };
    if pe_sig != 0x00004550 {
        return None;
    }
    let num_sec = unsafe { ptr::read_unaligned((base + pe_off + 6) as *const u16) } as usize;
    let opt_size = unsafe { ptr::read_unaligned((base + pe_off + 20) as *const u16) } as usize;
    let sec_base = base + pe_off + 24 + opt_size;

    for i in 0..num_sec {
        let sh = sec_base + i * 40;
        let raw_name = unsafe { std::slice::from_raw_parts(sh as *const u8, 8) };
        let len = raw_name.iter().position(|&b| b == 0).unwrap_or(8);
        if &raw_name[..len] == name {
            let vsize = unsafe { ptr::read_unaligned((sh + 8) as *const u32) } as usize;
            let vaddr = unsafe { ptr::read_unaligned((sh + 12) as *const u32) } as usize;
            return Some(Section {
                start: base + vaddr,
                size: vsize,
            });
        }
    }
    None
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

pub unsafe fn detect_ue_version(rdata: &[u8]) -> String {
    let prefixes: [&[u8]; 2] = [
        b"+\0+\0U\0E\05\0+\0R\0e\0l\0e\0a\0s\0e\0-\0",
        b"+\0+\0U\0E\04\0+\0R\0e\0l\0e\0a\0s\0e\0-\0",
    ];
    for pfx in prefixes {
        if let Some(pos) = find_subslice(rdata, pfx) {
            let mut u16s = Vec::new();
            let mut i = pos;
            while i + 1 < rdata.len() && u16s.len() < 48 {
                let ch = u16::from_le_bytes([rdata[i], rdata[i + 1]]);
                if ch == 0 || ch < 0x20 || ch > 0x7E {
                    break;
                }
                u16s.push(ch);
                i += 2;
            }
            if !u16s.is_empty() {
                return String::from_utf16_lossy(&u16s);
            }
        }
    }
    "Unknown UE".to_string()
}

pub unsafe fn auto_patch_mosaic_cvars(base: usize) -> Vec<String> {
    let mut patched = Vec::new();
    let Some(text_sec) = (unsafe { find_section(base, b".text") }) else {
        return patched;
    };
    let Some(rdata_sec) = (unsafe { find_section(base, b".rdata") }) else {
        return patched;
    };
    let text = unsafe { std::slice::from_raw_parts(text_sec.start as *const u8, text_sec.size) };
    let rdata = unsafe { std::slice::from_raw_parts(rdata_sec.start as *const u8, rdata_sec.size) };

    // Find UTF-16LE CVar-like strings containing "Mosaic" and "." (excluding "Demosaic")
    let needle_u16 = b"M\0o\0s\0a\0i\0c\0";
    let mut cvar_vas: Vec<(usize, String)> = Vec::new();
    let mut pos = 0usize;
    while pos + needle_u16.len() <= rdata.len() {
        let Some(rel) = find_subslice(&rdata[pos..], needle_u16) else {
            break;
        };
        let hit = pos + rel;
        // Walk backwards to find UTF-16LE string start
        let mut s = hit;
        while s >= 2 {
            let ch = u16::from_le_bytes([rdata[s - 2], rdata[s - 1]]);
            if (0x2E..=0x7A).contains(&ch) && ch != 0x2F && ch != 0x5C && ch != 0x20 {
                s -= 2;
            } else {
                break;
            }
        }
        // Walk forwards to find null terminator
        let mut e = hit + needle_u16.len();
        let mut valid_end = false;
        while e + 1 < rdata.len() && (e - s) < 128 {
            let ch = u16::from_le_bytes([rdata[e], rdata[e + 1]]);
            if ch == 0 {
                valid_end = true;
                break;
            }
            if (0x2E..=0x7A).contains(&ch) && ch != 0x2F && ch != 0x5C && ch != 0x20 {
                e += 2;
            } else {
                break;
            }
        }
        if valid_end && e > s {
            let u16s: Vec<u16> = rdata[s..e]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            let name = String::from_utf16_lossy(&u16s);
            let lower = name.to_ascii_lowercase();
            if name.contains('.') && !lower.contains("demosaic") && !name.contains("SK_") && !name.contains("M_") {
                cvar_vas.push((rdata_sec.start + s, name));
            }
        }
        pos = hit + 2;
    }

    if cvar_vas.is_empty() {
        return patched;
    }

    // Scan .text for `lea r8, [rip + disp32]` (4C 8D 05 <disp32>) targeting any discovered CVar string
    let orig_imm: [u8; 8] = [0xC7, 0x44, 0x24, 0x40, 0x00, 0x00, 0x80, 0xBF];
    for i in 0..text.len().saturating_sub(7) {
        if text[i] == 0x4C && text[i + 1] == 0x8D && text[i + 2] == 0x05 {
            let disp = i32::from_le_bytes([text[i + 3], text[i + 4], text[i + 5], text[i + 6]]) as isize;
            let target = (text_sec.start + i + 7).wrapping_add_signed(disp);
            if let Some((_, name)) = cvar_vas.iter().find(|(va, _)| *va == target) {
                let win_start = i.saturating_sub(32);
                let win = &text[win_start..i];
                if let Some(rel) = find_subslice(win, &orig_imm) {
                    let patch_addr = text_sec.start + win_start + rel + 4;
                    let mut old_prot: DWORD = 0;
                    if unsafe { VirtualProtect(patch_addr as LPVOID, 4, PAGE_EXECUTE_READWRITE, &mut old_prot) } != 0 {
                        unsafe {
                            ptr::write_unaligned(patch_addr as *mut u32, 0u32);
                            let mut dummy: DWORD = 0;
                            VirtualProtect(patch_addr as LPVOID, 4, old_prot, &mut dummy);
                            FlushInstructionCache(GetCurrentProcess(), patch_addr as LPCVOID, 4);
                        }
                        patched.push(format!("{name} @ 0x{patch_addr:016X} (-1.0f -> 0.0f)"));
                    }
                }
            }
        }
    }
    patched
}

pub unsafe fn scan_ue_anchors(base: usize) -> Option<ScanResults> {
    let text_sec = unsafe { find_section(base, b".text") }?;
    let rdata_sec = unsafe { find_section(base, b".rdata") }?;
    let text = unsafe { std::slice::from_raw_parts(text_sec.start as *const u8, text_sec.size) };
    let rdata = unsafe { std::slice::from_raw_parts(rdata_sec.start as *const u8, rdata_sec.size) };

    let ue_version = unsafe { detect_ue_version(rdata) };

    // 1. GNames consensus vote
    // Pattern A: 74 09 48 8D [05|0D|15|1D] <disp32> EB 16
    // Pattern B: 48 8D 0D <disp32> E8 ?? ?? ?? ?? C6 05 ?? ?? ?? ?? 01
    let mut gnames_votes: HashMap<usize, usize> = HashMap::new();
    for i in 0..text.len().saturating_sub(19) {
        if text[i] == 0x74
            && text[i + 1] == 0x09
            && text[i + 2] == 0x48
            && text[i + 3] == 0x8D
            && matches!(text[i + 4], 0x05 | 0x0D | 0x15 | 0x1D)
            && text[i + 9] == 0xEB
            && text[i + 10] == 0x16
        {
            let disp = i32::from_le_bytes([text[i + 5], text[i + 6], text[i + 7], text[i + 8]]) as isize;
            let va = (text_sec.start + i + 9).wrapping_add_signed(disp);
            *gnames_votes.entry(va).or_insert(0) += 1;
        }
        if text[i] == 0x48
            && text[i + 1] == 0x8D
            && text[i + 2] == 0x0D
            && text[i + 7] == 0xE8
            && text[i + 12] == 0xC6
            && text[i + 13] == 0x05
            && text[i + 18] == 0x01
        {
            let disp = i32::from_le_bytes([text[i + 3], text[i + 4], text[i + 5], text[i + 6]]) as isize;
            let va = (text_sec.start + i + 7).wrapping_add_signed(disp);
            *gnames_votes.entry(va).or_insert(0) += 1;
        }
    }
    let mut gnames_candidates: Vec<(usize, usize)> = gnames_votes.into_iter().collect();
    gnames_candidates.sort_by(|a, b| b.1.cmp(&a.1));

    // 2. GObjects consensus vote
    // Pattern: 48 8B 05 <disp32> 48 8B 0C C8 [48|4C] 8D 04 D1
    let mut gobjects_votes: HashMap<usize, usize> = HashMap::new();
    for i in 0..text.len().saturating_sub(15) {
        if text[i] == 0x48
            && text[i + 1] == 0x8B
            && text[i + 2] == 0x05
            && text[i + 7] == 0x48
            && text[i + 8] == 0x8B
            && text[i + 9] == 0x0C
            && text[i + 10] == 0xC8
            && (text[i + 11] == 0x48 || text[i + 11] == 0x4C)
            && text[i + 12] == 0x8D
            && text[i + 13] == 0x04
            && text[i + 14] == 0xD1
        {
            let disp = i32::from_le_bytes([text[i + 3], text[i + 4], text[i + 5], text[i + 6]]) as isize;
            let va = (text_sec.start + i + 7).wrapping_add_signed(disp);
            *gobjects_votes.entry(va).or_insert(0) += 1;
        }
    }
    let gobjects_addr = gobjects_votes
        .into_iter()
        .max_by_key(|&(_, count)| count)
        .map(|(va, _)| va);

    // 3. UObject::ProcessEvent
    // Prologue: 40 55 56 57 41 54 41 55 41 56 41 57 48 81 EC
    // Followed within 0x180 bytes by `test dword ptr [reg+disp], 0x400` (F7 <modrm>=0x40..0xFF ... 00 04 00 00)
    const PE_PROLOGUE: [u8; 15] = [
        0x40, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x81, 0xEC,
    ];
    let mut process_event_addr = None;
    let mut pos = 0usize;
    while pos + PE_PROLOGUE.len() <= text.len() {
        let Some(rel) = find_subslice(&text[pos..], &PE_PROLOGUE) else {
            break;
        };
        let hit = pos + rel;
        let win_end = (hit + 0x180).min(text.len());
        let win = &text[hit..win_end];
        let mut has_native_check = false;
        for j in 0..win.len().saturating_sub(10) {
            if win[j] == 0xF7 && win[j + 1] >= 0x40 {
                // disp8 (mod=01 -> 0x40..0x7F) or disp32 (mod=10 -> 0x80..0xBF)
                let imm_off = if win[j + 1] < 0x80 { j + 3 } else { j + 6 };
                if imm_off + 4 <= win.len()
                    && win[imm_off] == 0x00
                    && win[imm_off + 1] == 0x04
                    && win[imm_off + 2] == 0x00
                    && win[imm_off + 3] == 0x00
                {
                    has_native_check = true;
                    break;
                }
            }
        }
        if has_native_check {
            process_event_addr = Some(text_sec.start + hit);
            break;
        }
        pos = hit + 1;
    }

    Some(ScanResults {
        ue_version,
        gnames_candidates,
        gobjects_addr,
        process_event_addr,
    })
}
