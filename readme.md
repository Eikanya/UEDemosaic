# UEDemosaic v1.0.0

Universal Unreal Engine 4 / 5 runtime demosaic proxy plugin (`dwmapi.dll`), written in pure Rust with zero external runtime dependencies.

## Features

- **Cross-version UE 4.26 – UE 5.8+ support**: Automatically locates `FNamePool` (`GNames`), `GUObjectArray` (`GObjects`), and `UObject::ProcessEvent` via consensus AOB voting, and auto-probes `FUObjectArray` / `FUObjectItem` field layouts across UE 4.26–5.4 and UE 5.5–5.8+.
- **Full `dwmapi.dll` proxy (118 exports)**: Forwards all 44 named functions and 74 internal ordinals (including `@137` required by `d3d9.dll` on UE4) via zero-overhead x64 tail jumps.
- **DX11 & DX12 compatible**: Works at the UE engine object layer rather than D3D11 shader hashing, so DX12 / Lumen / SM6 games work out of the box without `-dx11`.
- **Smart multi-layer demosaic**:
  - **Dedicated mosaic components** (`[HIDE-COMP]`): Hides `UMosaicComponent` / `SK_Mosaic` / pure-mosaic meshes via `SetHiddenInGame(true)` + `SetVisibility(false)` and clears UE5 `OverlayMaterial`.
  - **Composite character body meshes** (`[HIDE-SLOT]`): Uses `USkinnedMeshComponent::ShowMaterialSection` to hide **only** the mosaic material slots while keeping hair, body, and face intact.
  - **PostProcess mosaic materials** (`[HIDE-PP]`): Zeroes blendable weight of discovered PostProcess mosaic materials on active `PostProcessComponent` and `CameraComponent` instances.
  - **CVar auto-disable** (`[CVAR]`): Automatically zeroes `*Mosaic*` float CVar default initializers (such as `Gal.XRay.MosaicCell`) before C++ static initialization.
- **Low-overhead GameThread execution**: Subclasses `UnrealWindow` with fast/full dual-tier scanning and a clean-component cache (sub-millisecond steady-state overhead), cleanly restoring `WndProc` on exit.

## Hotkeys

| Key | Action |
| :--- | :--- |
| `F7` | Pause / resume demosaic (restores hidden components and material slots on pause) |
| `F8` | Export `UEDemosaic_Report.txt` (engine anchors, hidden targets, suspect materials, PostProcess objects, scan timing) |
| `F9` | Hot-reload `UEDemosaic.ini` and trigger an immediate full rescan (no game restart needed) |
| `F10` | Clear clean cache and force an immediate full rescan |

## Installation

1. Copy `target\release\dwmapi.dll` and `UEDemosaic.ini` into the game's `Binaries\Win64\` directory (next to `*-Win64-Shipping.exe`).
2. Launch the game normally.
3. Check `UEDemosaic.log` in the same folder to confirm `[UE] Ready` and `[HIDE-*]` entries.
4. If a new game uses an unusual mosaic name, press `F8`, inspect `UEDemosaic_Report.txt`, add the keyword to `UEDemosaic.ini`, and press `F9` in-game to apply immediately.
5. To uninstall, delete `dwmapi.dll` (and `UEDemosaic.ini`).

## Building

Requires Rust (`x86_64-pc-windows-msvc`):

```powershell
.\build.ps1
# Or build and deploy directly to a game's Binaries\Win64 folder:
.\build.ps1 -DeployTo "C:\Path\To\Game\Binaries\Win64"
```
