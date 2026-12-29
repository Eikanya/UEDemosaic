#![allow(non_snake_case, dead_code)]

use std::arch::global_asm;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

type HMODULE = *mut c_void;
type UINT = u32;
type LPCSTR = *const u8;
type LPCWSTR = *const u16;
type LPWSTR = *mut u16;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemDirectoryW(lpBuffer: LPWSTR, uSize: UINT) -> UINT;
    fn LoadLibraryW(lpLibFileName: LPCWSTR) -> HMODULE;
    fn GetProcAddress(hModule: HMODULE, lpProcName: LPCSTR) -> *const c_void;
}

#[unsafe(no_mangle)]
pub static mut DWM_PROCS: [usize; 118] = [0; 118];

static INITIALIZED: AtomicBool = AtomicBool::new(false);

pub unsafe fn init() {
    if INITIALIZED.swap(true, Ordering::AcqRel) {
        return;
    }
    let mut buf = [0u16; 520];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), 480) } as usize;
    if len == 0 || len >= 480 {
        return;
    }
    let suffix: [u16; 12] = [
        b'\\' as u16, b'd' as u16, b'w' as u16, b'm' as u16, b'a' as u16, b'p' as u16,
        b'i' as u16, b'.' as u16, b'd' as u16, b'l' as u16, b'l' as u16, 0,
    ];
    for (i, &ch) in suffix.iter().enumerate() {
        buf[len + i] = ch;
    }
    let h = unsafe { LoadLibraryW(buf.as_ptr()) };
    if h.is_null() {
        return;
    }
    unsafe {
        DWM_PROCS[0] = GetProcAddress(h, 100usize as *const u8) as usize;
        DWM_PROCS[1] = GetProcAddress(h, 101usize as *const u8) as usize;
        DWM_PROCS[2] = GetProcAddress(h, 102usize as *const u8) as usize;
        DWM_PROCS[3] = GetProcAddress(h, 103usize as *const u8) as usize;
        DWM_PROCS[4] = GetProcAddress(h, 104usize as *const u8) as usize;
        DWM_PROCS[5] = GetProcAddress(h, 105usize as *const u8) as usize;
        DWM_PROCS[6] = GetProcAddress(h, 106usize as *const u8) as usize;
        DWM_PROCS[7] = GetProcAddress(h, 107usize as *const u8) as usize;
        DWM_PROCS[8] = GetProcAddress(h, 108usize as *const u8) as usize;
        DWM_PROCS[9] = GetProcAddress(h, 109usize as *const u8) as usize;
        DWM_PROCS[10] = GetProcAddress(h, 110usize as *const u8) as usize;
        DWM_PROCS[11] = GetProcAddress(h, 111usize as *const u8) as usize;
        DWM_PROCS[12] = GetProcAddress(h, 112usize as *const u8) as usize;
        DWM_PROCS[13] = GetProcAddress(h, 113usize as *const u8) as usize;
        DWM_PROCS[14] = GetProcAddress(h, 114usize as *const u8) as usize;
        DWM_PROCS[15] = GetProcAddress(h, 115usize as *const u8) as usize;
        DWM_PROCS[16] = GetProcAddress(h, 116usize as *const u8) as usize;
        DWM_PROCS[17] = GetProcAddress(h, 117usize as *const u8) as usize;
        DWM_PROCS[18] = GetProcAddress(h, 118usize as *const u8) as usize;
        DWM_PROCS[19] = GetProcAddress(h, 119usize as *const u8) as usize;
        DWM_PROCS[20] = GetProcAddress(h, 120usize as *const u8) as usize;
        DWM_PROCS[21] = GetProcAddress(h, 121usize as *const u8) as usize;
        DWM_PROCS[22] = GetProcAddress(h, 122usize as *const u8) as usize;
        DWM_PROCS[23] = GetProcAddress(h, 123usize as *const u8) as usize;
        DWM_PROCS[24] = GetProcAddress(h, 124usize as *const u8) as usize;
        DWM_PROCS[25] = GetProcAddress(h, 125usize as *const u8) as usize;
        DWM_PROCS[26] = GetProcAddress(h, 126usize as *const u8) as usize;
        DWM_PROCS[27] = GetProcAddress(h, 127usize as *const u8) as usize;
        DWM_PROCS[28] = GetProcAddress(h, 128usize as *const u8) as usize;
        DWM_PROCS[29] = GetProcAddress(h, 129usize as *const u8) as usize;
        DWM_PROCS[30] = GetProcAddress(h, 130usize as *const u8) as usize;
        DWM_PROCS[31] = GetProcAddress(h, 131usize as *const u8) as usize;
        DWM_PROCS[32] = GetProcAddress(h, 132usize as *const u8) as usize;
        DWM_PROCS[33] = GetProcAddress(h, 133usize as *const u8) as usize;
        DWM_PROCS[34] = GetProcAddress(h, 134usize as *const u8) as usize;
        DWM_PROCS[35] = GetProcAddress(h, 135usize as *const u8) as usize;
        DWM_PROCS[36] = GetProcAddress(h, 136usize as *const u8) as usize;
        DWM_PROCS[37] = GetProcAddress(h, 137usize as *const u8) as usize;
        DWM_PROCS[38] = GetProcAddress(h, 138usize as *const u8) as usize;
        DWM_PROCS[39] = GetProcAddress(h, 139usize as *const u8) as usize;
        DWM_PROCS[40] = GetProcAddress(h, 140usize as *const u8) as usize;
        DWM_PROCS[41] = GetProcAddress(h, 141usize as *const u8) as usize;
        DWM_PROCS[42] = GetProcAddress(h, 142usize as *const u8) as usize;
        DWM_PROCS[43] = GetProcAddress(h, 143usize as *const u8) as usize;
        DWM_PROCS[44] = GetProcAddress(h, 144usize as *const u8) as usize;
        DWM_PROCS[45] = GetProcAddress(h, 145usize as *const u8) as usize;
        DWM_PROCS[46] = GetProcAddress(h, 146usize as *const u8) as usize;
        DWM_PROCS[47] = GetProcAddress(h, 147usize as *const u8) as usize;
        DWM_PROCS[48] = GetProcAddress(h, 148usize as *const u8) as usize;
        DWM_PROCS[49] = GetProcAddress(h, 149usize as *const u8) as usize;
        DWM_PROCS[50] = GetProcAddress(h, 150usize as *const u8) as usize;
        DWM_PROCS[51] = GetProcAddress(h, 151usize as *const u8) as usize;
        DWM_PROCS[52] = GetProcAddress(h, 152usize as *const u8) as usize;
        DWM_PROCS[53] = GetProcAddress(h, 153usize as *const u8) as usize;
        DWM_PROCS[54] = GetProcAddress(h, 154usize as *const u8) as usize;
        DWM_PROCS[55] = GetProcAddress(h, 155usize as *const u8) as usize;
        DWM_PROCS[56] = GetProcAddress(h, 156usize as *const u8) as usize;
        DWM_PROCS[57] = GetProcAddress(h, 157usize as *const u8) as usize;
        DWM_PROCS[58] = GetProcAddress(h, 158usize as *const u8) as usize;
        DWM_PROCS[59] = GetProcAddress(h, 159usize as *const u8) as usize;
        DWM_PROCS[60] = GetProcAddress(h, 160usize as *const u8) as usize;
        DWM_PROCS[61] = GetProcAddress(h, 161usize as *const u8) as usize;
        DWM_PROCS[62] = GetProcAddress(h, 162usize as *const u8) as usize;
        DWM_PROCS[63] = GetProcAddress(h, 163usize as *const u8) as usize;
        DWM_PROCS[64] = GetProcAddress(h, 164usize as *const u8) as usize;
        DWM_PROCS[65] = GetProcAddress(h, 165usize as *const u8) as usize;
        DWM_PROCS[66] = GetProcAddress(h, 166usize as *const u8) as usize;
        DWM_PROCS[67] = GetProcAddress(h, 167usize as *const u8) as usize;
        DWM_PROCS[68] = GetProcAddress(h, 168usize as *const u8) as usize;
        DWM_PROCS[69] = GetProcAddress(h, 169usize as *const u8) as usize;
        DWM_PROCS[70] = GetProcAddress(h, 170usize as *const u8) as usize;
        DWM_PROCS[71] = GetProcAddress(h, 171usize as *const u8) as usize;
        DWM_PROCS[72] = GetProcAddress(h, 172usize as *const u8) as usize;
        DWM_PROCS[73] = GetProcAddress(h, 173usize as *const u8) as usize;
        DWM_PROCS[74] = GetProcAddress(h, 174usize as *const u8) as usize;
        DWM_PROCS[75] = GetProcAddress(h, 175usize as *const u8) as usize;
        DWM_PROCS[76] = GetProcAddress(h, 176usize as *const u8) as usize;
        DWM_PROCS[77] = GetProcAddress(h, 177usize as *const u8) as usize;
        DWM_PROCS[78] = GetProcAddress(h, 178usize as *const u8) as usize;
        DWM_PROCS[79] = GetProcAddress(h, 179usize as *const u8) as usize;
        DWM_PROCS[80] = GetProcAddress(h, 180usize as *const u8) as usize;
        DWM_PROCS[81] = GetProcAddress(h, 181usize as *const u8) as usize;
        DWM_PROCS[82] = GetProcAddress(h, 182usize as *const u8) as usize;
        DWM_PROCS[83] = GetProcAddress(h, 183usize as *const u8) as usize;
        DWM_PROCS[84] = GetProcAddress(h, 184usize as *const u8) as usize;
        DWM_PROCS[85] = GetProcAddress(h, 185usize as *const u8) as usize;
        DWM_PROCS[86] = GetProcAddress(h, 186usize as *const u8) as usize;
        DWM_PROCS[87] = GetProcAddress(h, 187usize as *const u8) as usize;
        DWM_PROCS[88] = GetProcAddress(h, 188usize as *const u8) as usize;
        DWM_PROCS[89] = GetProcAddress(h, 189usize as *const u8) as usize;
        DWM_PROCS[90] = GetProcAddress(h, 190usize as *const u8) as usize;
        DWM_PROCS[91] = GetProcAddress(h, 191usize as *const u8) as usize;
        DWM_PROCS[92] = GetProcAddress(h, 192usize as *const u8) as usize;
        DWM_PROCS[93] = GetProcAddress(h, 193usize as *const u8) as usize;
        DWM_PROCS[94] = GetProcAddress(h, 194usize as *const u8) as usize;
        DWM_PROCS[95] = GetProcAddress(h, 195usize as *const u8) as usize;
        DWM_PROCS[96] = GetProcAddress(h, 196usize as *const u8) as usize;
        DWM_PROCS[97] = GetProcAddress(h, 197usize as *const u8) as usize;
        DWM_PROCS[98] = GetProcAddress(h, 198usize as *const u8) as usize;
        DWM_PROCS[99] = GetProcAddress(h, 199usize as *const u8) as usize;
        DWM_PROCS[100] = GetProcAddress(h, 200usize as *const u8) as usize;
        DWM_PROCS[101] = GetProcAddress(h, 201usize as *const u8) as usize;
        DWM_PROCS[102] = GetProcAddress(h, 202usize as *const u8) as usize;
        DWM_PROCS[103] = GetProcAddress(h, 203usize as *const u8) as usize;
        DWM_PROCS[104] = GetProcAddress(h, 204usize as *const u8) as usize;
        DWM_PROCS[105] = GetProcAddress(h, 205usize as *const u8) as usize;
        DWM_PROCS[106] = GetProcAddress(h, 206usize as *const u8) as usize;
        DWM_PROCS[107] = GetProcAddress(h, 207usize as *const u8) as usize;
        DWM_PROCS[108] = GetProcAddress(h, 208usize as *const u8) as usize;
        DWM_PROCS[109] = GetProcAddress(h, 209usize as *const u8) as usize;
        DWM_PROCS[110] = GetProcAddress(h, 210usize as *const u8) as usize;
        DWM_PROCS[111] = GetProcAddress(h, 211usize as *const u8) as usize;
        DWM_PROCS[112] = GetProcAddress(h, 212usize as *const u8) as usize;
        DWM_PROCS[113] = GetProcAddress(h, 213usize as *const u8) as usize;
        DWM_PROCS[114] = GetProcAddress(h, 214usize as *const u8) as usize;
        DWM_PROCS[115] = GetProcAddress(h, 215usize as *const u8) as usize;
        DWM_PROCS[116] = GetProcAddress(h, 216usize as *const u8) as usize;
        DWM_PROCS[117] = GetProcAddress(h, 217usize as *const u8) as usize;
    }
}

global_asm!(
    ".global _dwm_jmp_100",
    "_dwm_jmp_100:",
    "jmp qword ptr [rip + DWM_PROCS + 0]",
    ".global _dwm_jmp_101",
    "_dwm_jmp_101:",
    "jmp qword ptr [rip + DWM_PROCS + 8]",
    ".global _dwm_jmp_102",
    "_dwm_jmp_102:",
    "jmp qword ptr [rip + DWM_PROCS + 16]",
    ".global _dwm_jmp_103",
    "_dwm_jmp_103:",
    "jmp qword ptr [rip + DWM_PROCS + 24]",
    ".global _dwm_jmp_104",
    "_dwm_jmp_104:",
    "jmp qword ptr [rip + DWM_PROCS + 32]",
    ".global _dwm_jmp_105",
    "_dwm_jmp_105:",
    "jmp qword ptr [rip + DWM_PROCS + 40]",
    ".global _dwm_jmp_106",
    "_dwm_jmp_106:",
    "jmp qword ptr [rip + DWM_PROCS + 48]",
    ".global _dwm_jmp_107",
    "_dwm_jmp_107:",
    "jmp qword ptr [rip + DWM_PROCS + 56]",
    ".global _dwm_jmp_108",
    "_dwm_jmp_108:",
    "jmp qword ptr [rip + DWM_PROCS + 64]",
    ".global _dwm_jmp_109",
    "_dwm_jmp_109:",
    "jmp qword ptr [rip + DWM_PROCS + 72]",
    ".global _dwm_jmp_110",
    "_dwm_jmp_110:",
    "jmp qword ptr [rip + DWM_PROCS + 80]",
    ".global _dwm_jmp_111",
    "_dwm_jmp_111:",
    "jmp qword ptr [rip + DWM_PROCS + 88]",
    ".global _dwm_jmp_112",
    "_dwm_jmp_112:",
    "jmp qword ptr [rip + DWM_PROCS + 96]",
    ".global _dwm_jmp_113",
    "_dwm_jmp_113:",
    "jmp qword ptr [rip + DWM_PROCS + 104]",
    ".global _dwm_jmp_114",
    "_dwm_jmp_114:",
    "jmp qword ptr [rip + DWM_PROCS + 112]",
    ".global _dwm_jmp_115",
    "_dwm_jmp_115:",
    "jmp qword ptr [rip + DWM_PROCS + 120]",
    ".global _dwm_jmp_116",
    "_dwm_jmp_116:",
    "jmp qword ptr [rip + DWM_PROCS + 128]",
    ".global _dwm_jmp_117",
    "_dwm_jmp_117:",
    "jmp qword ptr [rip + DWM_PROCS + 136]",
    ".global _dwm_jmp_118",
    "_dwm_jmp_118:",
    "jmp qword ptr [rip + DWM_PROCS + 144]",
    ".global _dwm_jmp_119",
    "_dwm_jmp_119:",
    "jmp qword ptr [rip + DWM_PROCS + 152]",
    ".global _dwm_jmp_120",
    "_dwm_jmp_120:",
    "jmp qword ptr [rip + DWM_PROCS + 160]",
    ".global _dwm_jmp_121",
    "_dwm_jmp_121:",
    "jmp qword ptr [rip + DWM_PROCS + 168]",
    ".global _dwm_jmp_122",
    "_dwm_jmp_122:",
    "jmp qword ptr [rip + DWM_PROCS + 176]",
    ".global _dwm_jmp_123",
    "_dwm_jmp_123:",
    "jmp qword ptr [rip + DWM_PROCS + 184]",
    ".global _dwm_jmp_124",
    "_dwm_jmp_124:",
    "jmp qword ptr [rip + DWM_PROCS + 192]",
    ".global _dwm_jmp_125",
    "_dwm_jmp_125:",
    "jmp qword ptr [rip + DWM_PROCS + 200]",
    ".global _dwm_jmp_126",
    "_dwm_jmp_126:",
    "jmp qword ptr [rip + DWM_PROCS + 208]",
    ".global _dwm_jmp_127",
    "_dwm_jmp_127:",
    "jmp qword ptr [rip + DWM_PROCS + 216]",
    ".global _dwm_jmp_128",
    "_dwm_jmp_128:",
    "jmp qword ptr [rip + DWM_PROCS + 224]",
    ".global _dwm_jmp_129",
    "_dwm_jmp_129:",
    "jmp qword ptr [rip + DWM_PROCS + 232]",
    ".global _dwm_jmp_130",
    "_dwm_jmp_130:",
    "jmp qword ptr [rip + DWM_PROCS + 240]",
    ".global _dwm_jmp_131",
    "_dwm_jmp_131:",
    "jmp qword ptr [rip + DWM_PROCS + 248]",
    ".global _dwm_jmp_132",
    "_dwm_jmp_132:",
    "jmp qword ptr [rip + DWM_PROCS + 256]",
    ".global _dwm_jmp_133",
    "_dwm_jmp_133:",
    "jmp qword ptr [rip + DWM_PROCS + 264]",
    ".global _dwm_jmp_134",
    "_dwm_jmp_134:",
    "jmp qword ptr [rip + DWM_PROCS + 272]",
    ".global _dwm_jmp_135",
    "_dwm_jmp_135:",
    "jmp qword ptr [rip + DWM_PROCS + 280]",
    ".global _dwm_jmp_136",
    "_dwm_jmp_136:",
    "jmp qword ptr [rip + DWM_PROCS + 288]",
    ".global _dwm_jmp_137",
    "_dwm_jmp_137:",
    "jmp qword ptr [rip + DWM_PROCS + 296]",
    ".global _dwm_jmp_138",
    "_dwm_jmp_138:",
    "jmp qword ptr [rip + DWM_PROCS + 304]",
    ".global _dwm_jmp_139",
    "_dwm_jmp_139:",
    "jmp qword ptr [rip + DWM_PROCS + 312]",
    ".global _dwm_jmp_140",
    "_dwm_jmp_140:",
    "jmp qword ptr [rip + DWM_PROCS + 320]",
    ".global _dwm_jmp_141",
    "_dwm_jmp_141:",
    "jmp qword ptr [rip + DWM_PROCS + 328]",
    ".global _dwm_jmp_142",
    "_dwm_jmp_142:",
    "jmp qword ptr [rip + DWM_PROCS + 336]",
    ".global _dwm_jmp_143",
    "_dwm_jmp_143:",
    "jmp qword ptr [rip + DWM_PROCS + 344]",
    ".global _dwm_jmp_144",
    "_dwm_jmp_144:",
    "jmp qword ptr [rip + DWM_PROCS + 352]",
    ".global _dwm_jmp_145",
    "_dwm_jmp_145:",
    "jmp qword ptr [rip + DWM_PROCS + 360]",
    ".global _dwm_jmp_146",
    "_dwm_jmp_146:",
    "jmp qword ptr [rip + DWM_PROCS + 368]",
    ".global _dwm_jmp_147",
    "_dwm_jmp_147:",
    "jmp qword ptr [rip + DWM_PROCS + 376]",
    ".global _dwm_jmp_148",
    "_dwm_jmp_148:",
    "jmp qword ptr [rip + DWM_PROCS + 384]",
    ".global _dwm_jmp_149",
    "_dwm_jmp_149:",
    "jmp qword ptr [rip + DWM_PROCS + 392]",
    ".global _dwm_jmp_150",
    "_dwm_jmp_150:",
    "jmp qword ptr [rip + DWM_PROCS + 400]",
    ".global _dwm_jmp_151",
    "_dwm_jmp_151:",
    "jmp qword ptr [rip + DWM_PROCS + 408]",
    ".global _dwm_jmp_152",
    "_dwm_jmp_152:",
    "jmp qword ptr [rip + DWM_PROCS + 416]",
    ".global _dwm_jmp_153",
    "_dwm_jmp_153:",
    "jmp qword ptr [rip + DWM_PROCS + 424]",
    ".global _dwm_jmp_154",
    "_dwm_jmp_154:",
    "jmp qword ptr [rip + DWM_PROCS + 432]",
    ".global _dwm_jmp_155",
    "_dwm_jmp_155:",
    "jmp qword ptr [rip + DWM_PROCS + 440]",
    ".global _dwm_jmp_156",
    "_dwm_jmp_156:",
    "jmp qword ptr [rip + DWM_PROCS + 448]",
    ".global _dwm_jmp_157",
    "_dwm_jmp_157:",
    "jmp qword ptr [rip + DWM_PROCS + 456]",
    ".global _dwm_jmp_158",
    "_dwm_jmp_158:",
    "jmp qword ptr [rip + DWM_PROCS + 464]",
    ".global _dwm_jmp_159",
    "_dwm_jmp_159:",
    "jmp qword ptr [rip + DWM_PROCS + 472]",
    ".global _dwm_jmp_160",
    "_dwm_jmp_160:",
    "jmp qword ptr [rip + DWM_PROCS + 480]",
    ".global _dwm_jmp_161",
    "_dwm_jmp_161:",
    "jmp qword ptr [rip + DWM_PROCS + 488]",
    ".global _dwm_jmp_162",
    "_dwm_jmp_162:",
    "jmp qword ptr [rip + DWM_PROCS + 496]",
    ".global _dwm_jmp_163",
    "_dwm_jmp_163:",
    "jmp qword ptr [rip + DWM_PROCS + 504]",
    ".global _dwm_jmp_164",
    "_dwm_jmp_164:",
    "jmp qword ptr [rip + DWM_PROCS + 512]",
    ".global _dwm_jmp_165",
    "_dwm_jmp_165:",
    "jmp qword ptr [rip + DWM_PROCS + 520]",
    ".global _dwm_jmp_166",
    "_dwm_jmp_166:",
    "jmp qword ptr [rip + DWM_PROCS + 528]",
    ".global _dwm_jmp_167",
    "_dwm_jmp_167:",
    "jmp qword ptr [rip + DWM_PROCS + 536]",
    ".global _dwm_jmp_168",
    "_dwm_jmp_168:",
    "jmp qword ptr [rip + DWM_PROCS + 544]",
    ".global _dwm_jmp_169",
    "_dwm_jmp_169:",
    "jmp qword ptr [rip + DWM_PROCS + 552]",
    ".global _dwm_jmp_170",
    "_dwm_jmp_170:",
    "jmp qword ptr [rip + DWM_PROCS + 560]",
    ".global _dwm_jmp_171",
    "_dwm_jmp_171:",
    "jmp qword ptr [rip + DWM_PROCS + 568]",
    ".global _dwm_jmp_172",
    "_dwm_jmp_172:",
    "jmp qword ptr [rip + DWM_PROCS + 576]",
    ".global _dwm_jmp_173",
    "_dwm_jmp_173:",
    "jmp qword ptr [rip + DWM_PROCS + 584]",
    ".global _dwm_jmp_174",
    "_dwm_jmp_174:",
    "jmp qword ptr [rip + DWM_PROCS + 592]",
    ".global _dwm_jmp_175",
    "_dwm_jmp_175:",
    "jmp qword ptr [rip + DWM_PROCS + 600]",
    ".global _dwm_jmp_176",
    "_dwm_jmp_176:",
    "jmp qword ptr [rip + DWM_PROCS + 608]",
    ".global _dwm_jmp_177",
    "_dwm_jmp_177:",
    "jmp qword ptr [rip + DWM_PROCS + 616]",
    ".global _dwm_jmp_178",
    "_dwm_jmp_178:",
    "jmp qword ptr [rip + DWM_PROCS + 624]",
    ".global _dwm_jmp_179",
    "_dwm_jmp_179:",
    "jmp qword ptr [rip + DWM_PROCS + 632]",
    ".global _dwm_jmp_180",
    "_dwm_jmp_180:",
    "jmp qword ptr [rip + DWM_PROCS + 640]",
    ".global _dwm_jmp_181",
    "_dwm_jmp_181:",
    "jmp qword ptr [rip + DWM_PROCS + 648]",
    ".global _dwm_jmp_182",
    "_dwm_jmp_182:",
    "jmp qword ptr [rip + DWM_PROCS + 656]",
    ".global _dwm_jmp_183",
    "_dwm_jmp_183:",
    "jmp qword ptr [rip + DWM_PROCS + 664]",
    ".global _dwm_jmp_184",
    "_dwm_jmp_184:",
    "jmp qword ptr [rip + DWM_PROCS + 672]",
    ".global _dwm_jmp_185",
    "_dwm_jmp_185:",
    "jmp qword ptr [rip + DWM_PROCS + 680]",
    ".global _dwm_jmp_186",
    "_dwm_jmp_186:",
    "jmp qword ptr [rip + DWM_PROCS + 688]",
    ".global _dwm_jmp_187",
    "_dwm_jmp_187:",
    "jmp qword ptr [rip + DWM_PROCS + 696]",
    ".global _dwm_jmp_188",
    "_dwm_jmp_188:",
    "jmp qword ptr [rip + DWM_PROCS + 704]",
    ".global _dwm_jmp_189",
    "_dwm_jmp_189:",
    "jmp qword ptr [rip + DWM_PROCS + 712]",
    ".global _dwm_jmp_190",
    "_dwm_jmp_190:",
    "jmp qword ptr [rip + DWM_PROCS + 720]",
    ".global _dwm_jmp_191",
    "_dwm_jmp_191:",
    "jmp qword ptr [rip + DWM_PROCS + 728]",
    ".global _dwm_jmp_192",
    "_dwm_jmp_192:",
    "jmp qword ptr [rip + DWM_PROCS + 736]",
    ".global _dwm_jmp_193",
    "_dwm_jmp_193:",
    "jmp qword ptr [rip + DWM_PROCS + 744]",
    ".global _dwm_jmp_194",
    "_dwm_jmp_194:",
    "jmp qword ptr [rip + DWM_PROCS + 752]",
    ".global _dwm_jmp_195",
    "_dwm_jmp_195:",
    "jmp qword ptr [rip + DWM_PROCS + 760]",
    ".global _dwm_jmp_196",
    "_dwm_jmp_196:",
    "jmp qword ptr [rip + DWM_PROCS + 768]",
    ".global _dwm_jmp_197",
    "_dwm_jmp_197:",
    "jmp qword ptr [rip + DWM_PROCS + 776]",
    ".global _dwm_jmp_198",
    "_dwm_jmp_198:",
    "jmp qword ptr [rip + DWM_PROCS + 784]",
    ".global _dwm_jmp_199",
    "_dwm_jmp_199:",
    "jmp qword ptr [rip + DWM_PROCS + 792]",
    ".global _dwm_jmp_200",
    "_dwm_jmp_200:",
    "jmp qword ptr [rip + DWM_PROCS + 800]",
    ".global _dwm_jmp_201",
    "_dwm_jmp_201:",
    "jmp qword ptr [rip + DWM_PROCS + 808]",
    ".global _dwm_jmp_202",
    "_dwm_jmp_202:",
    "jmp qword ptr [rip + DWM_PROCS + 816]",
    ".global _dwm_jmp_203",
    "_dwm_jmp_203:",
    "jmp qword ptr [rip + DWM_PROCS + 824]",
    ".global _dwm_jmp_204",
    "_dwm_jmp_204:",
    "jmp qword ptr [rip + DWM_PROCS + 832]",
    ".global _dwm_jmp_205",
    "_dwm_jmp_205:",
    "jmp qword ptr [rip + DWM_PROCS + 840]",
    ".global _dwm_jmp_206",
    "_dwm_jmp_206:",
    "jmp qword ptr [rip + DWM_PROCS + 848]",
    ".global _dwm_jmp_207",
    "_dwm_jmp_207:",
    "jmp qword ptr [rip + DWM_PROCS + 856]",
    ".global _dwm_jmp_208",
    "_dwm_jmp_208:",
    "jmp qword ptr [rip + DWM_PROCS + 864]",
    ".global _dwm_jmp_209",
    "_dwm_jmp_209:",
    "jmp qword ptr [rip + DWM_PROCS + 872]",
    ".global _dwm_jmp_210",
    "_dwm_jmp_210:",
    "jmp qword ptr [rip + DWM_PROCS + 880]",
    ".global _dwm_jmp_211",
    "_dwm_jmp_211:",
    "jmp qword ptr [rip + DWM_PROCS + 888]",
    ".global _dwm_jmp_212",
    "_dwm_jmp_212:",
    "jmp qword ptr [rip + DWM_PROCS + 896]",
    ".global _dwm_jmp_213",
    "_dwm_jmp_213:",
    "jmp qword ptr [rip + DWM_PROCS + 904]",
    ".global _dwm_jmp_214",
    "_dwm_jmp_214:",
    "jmp qword ptr [rip + DWM_PROCS + 912]",
    ".global _dwm_jmp_215",
    "_dwm_jmp_215:",
    "jmp qword ptr [rip + DWM_PROCS + 920]",
    ".global _dwm_jmp_216",
    "_dwm_jmp_216:",
    "jmp qword ptr [rip + DWM_PROCS + 928]",
    ".global _dwm_jmp_217",
    "_dwm_jmp_217:",
    "jmp qword ptr [rip + DWM_PROCS + 936]",
);
