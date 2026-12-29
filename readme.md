# UEDemosaic

![Version](https://img.shields.io/badge/version-1.0.0-blue)
![Engine](https://img.shields.io/badge/Unreal%20Engine-4.26%20~%205.8%2B-orange)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-lightgrey)
![Language](https://img.shields.io/badge/language-Rust-red)

通用 Unreal Engine 4 / 5 运行时去码代理插件（`dwmapi.dll`），基于纯 Rust 静态编译，零外部运行库依赖，开箱兼容 DX11 与 DX12。

---

## 核心特性

- **跨代引擎自适应（UE 4.26 – UE 5.8+）**：通过众数投票 AOB 扫描与运行时自校验，自动定位 `FNamePool`（`GNames`）、`GUObjectArray`（`GObjects`）与 `UObject::ProcessEvent`，并自动探测 `FUObjectArray` / `FUObjectItem` 布局差异（兼容 UE 4.26–5.4 与 UE 5.5–5.8+）。
- **原生支持 DX11 与 DX12**：工作在 UE 引擎对象反射层，无需强切 `-dx11`，无需手工狩猎 3DMigoto Shader Hash，不误伤玻璃、水面等共用半透明着色器的场景元素。
- **完整 `dwmapi.dll` 代理透传（118 个导出）**：完整转发系统 `dwmapi.dll` 的全部 44 个命名函数与 74 个内部序数（含 UE4 `d3d9.dll` 所需的 `@137`），采用零栈开销的 x64 尾跳转实现。
- **四层通用去码管线**：
  - **独立马赛克组件（`[HIDE-COMP]`）**：对组件名/类名命中关键词或纯马赛克网格（如 `UMosaicComponent`、`SK_Mosaic`），通过 `SetHiddenInGame(true)` + `SetVisibility(false)` 隐藏并清除 UE5 `OverlayMaterial`。
  - **复合角色身体网格（`[HIDE-SLOT]`）**：对与角色身体共用同一个 `SkeletalMeshComponent` 的马赛克子材质槽位（如 `MT_Mosaic`、`M_Mosaic`），调用 `USkinnedMeshComponent::ShowMaterialSection` **仅隐藏马赛克槽位**，完整保留头发、皮肤与面部。
  - **后处理马赛克（`[HIDE-PP]`）**：对活跃的 `PostProcessComponent` 与 `CameraComponent` 自动将命中的后处理马赛克材质权重归零。
  - **控制台变量自动归零（`[CVAR]`）**：在启动初始化阶段自动发现并归零 `*Mosaic*` 浮点 CVar 默认值（如 `Gal.XRay.MosaicCell`）。
- **低开销 GameThread 调度**：通过子类化 `UnrealWindow` 在 UE 主游戏线程安全执行，采用快扫（500ms 仅保活已命中目标）+ 全扫（2500ms 配合干净组件缓存）双速架构，退出时自动恢复原窗口过程。

---

## 快速安装与使用

1. 将编译好的单个 `target\release\dwmapi.dll` 复制到游戏的 `Binaries\Win64\` 目录（与 `*-Win64-Shipping.exe` 同级）。
2. 正常启动游戏即可自动生效，**首次启动会自动在同目录生成默认 `UEDemosaic.ini`**，无需修改原版 `.exe` 或添加 `-dx11` 参数。
3. 可查看同目录生成的 `UEDemosaic.log`，确认 `[UE] Ready` 与 `[HIDE-*]` 命中记录。
4. 如需卸载，直接删除 `dwmapi.dll`（及自动生成的 `UEDemosaic.ini`、`UEDemosaic.log`）即可。

---

## 游戏内热键

| 热键 | 功能说明 |
| :--- | :--- |
| `F7` | 暂停 / 恢复去码（暂停时自动恢复已隐藏的组件与材质槽位） |
| `F8` | 导出诊断报告 `UEDemosaic_Report.txt`（含引擎定位状态、耗时、已隐藏目标、可疑材质资产与 PostProcess 对象） |
| `F9` | 热重载 `UEDemosaic.ini` 并立即重新扫描（修改关键词后无需重启游戏） |
| `F10` | 清空缓存并强制执行一次全量重扫 |

### 冷门新作自助适配流程
1. 进游戏马赛克场景后按 **`F8`**，打开 `Binaries\Win64\UEDemosaic_Report.txt`。
2. 在报告中找到对应马赛克组件名或材质名，将其关键词追加到 `UEDemosaic.ini` 的 `Keywords` 中。
3. 切回游戏按 **`F9`** 热重载配置，立即生效。

---

## 配置说明（`UEDemosaic.ini`）

首次启动游戏后，插件会在 `dwmapi.dll` 同目录自动生成 `UEDemosaic.ini`（若已存在则保留用户修改）。修改后在游戏内直接按 **`F9`** 即可热重载生效，无需重启游戏。

| 分节 | 配置项 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `[General]` | `Enabled` | `true` | 启动时是否默认开启去码（`true` / `false`） |
| `[General]` | `ScanIntervalMs` | `500` | 快扫保活周期（ms，范围 `150`–`10000`），仅重新隐藏已命中目标 |
| `[General]` | `FullScanIntervalMs` | `2500` | 全量发现扫描周期（ms，范围 `500`–`30000`），用于发现新出场角色 |
| `[General]` | `InitialDelayMs` | `2500` | 窗口创建后首次扫描延迟（ms，范围 `500`–`30000`） |
| `[General]` | `EnableLog` | `true` | 是否写入运行日志 `UEDemosaic.log` |
| `[Matching]` | `Keywords` | `mosaic, moza, censor, ...` | 马赛克匹配关键词，英文逗号分隔、不区分大小写；命中组件名、类名或材质名即生效 |
| `[Matching]` | `ExcludeKeywords` | `demosaic, ui_, icon, ...` | 排除关键词，优先级高于 `Keywords`，用于防止误伤 UI、玻璃、水面等 |
| `[Features]` | `EnablePostProcessDemosaic` | `true` | 是否自动将后处理马赛克材质权重归零 |
| `[Features]` | `AutoDisableMosaicCVars` | `true` | 启动时是否自动归零 `*Mosaic*` 浮点 CVar（修改后需重启游戏生效） |
| `[Hotkeys]` | `ToggleKey` | `0x76` (`F7`) | 暂停/恢复去码的 Windows 虚拟键码（支持 `0x..` 十六进制或十进制） |
| `[Hotkeys]` | `DumpReportKey` | `0x77` (`F8`) | 导出诊断报告 `UEDemosaic_Report.txt` 的键码 |
| `[Hotkeys]` | `ReloadConfigKey` | `0x78` (`F9`) | 热重载 `UEDemosaic.ini` 并重扫的键码 |
| `[Hotkeys]` | `RescanKey` | `0x79` (`F10`) | 清空缓存并强制全量重扫的键码 |

### 常见自定义场景
- **新增冷门马赛克关键词**：按 `F8` 在报告中看到类似 `M_CrotchBlur` 的材质名后，在 `Keywords` 末尾追加 `, crotchblur`，切回游戏按 `F9`。
- **误隐藏了某个正常物体**：在 `UEDemosaic.log` 里找到它的名称片段，追加到 `ExcludeKeywords` 末尾，按 `F9` 重载（按两次 `F7` 可立刻恢复显示）。
- **修改热键**：常用键码参考 `0x75=F6`、`0x76=F7`、`0x77=F8`、`0x78=F9`、`0x79=F10`、`0x7A=F11`、`0x7B=F12`。

---

## 从源码构建

需要 Rust 工具链（`x86_64-pc-windows-msvc`）：

```powershell
# 仅构建 Release 版 dwmapi.dll
.\build.ps1

# 构建并直接部署到指定游戏的 Binaries\Win64 目录
.\build.ps1 -DeployTo "C:\Path\To\Game\Binaries\Win64"
```

---

## 免责声明

本项目仅供个人单机游戏研究、图形与引擎反射技术学习使用，请勿用于网络游戏或任何违反软件许可协议的用途。
