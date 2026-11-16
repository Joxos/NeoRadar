# MSIX 打包与侧载

目标：把 Tauri 构建出的 `neoradar.exe` 包成可安装、可升级的 MSIX（侧载 + App Installer），不依赖 NSIS/MSI。

## 前置

- Rust（MSVC 工具链）+ Visual Studio 的 C++ 生成工具
- Windows SDK（`makeappx.exe` / `signtool.exe`；本机为 `10.0.28000`）
- pnpm
- 从 Developer PowerShell 运行脚本，或让脚本自己调用 `Launch-VsDevShell.ps1`

## 1. 生成并信任自签证书（一次性）

```powershell
New-Item -ItemType Directory -Force .\packaging\certs | Out-Null
$cert = New-SelfSignedCertificate `
  -Type Custom `
  -Subject "CN=NeoApeRadar Dev" `
  -KeyUsage DigitalSignature `
  -FriendlyName "NeoApeRadar Dev" `
  -CertStoreLocation "Cert:\CurrentUser\My" `
  -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")

$password = Read-Host -AsSecureString "PFX password"
Export-PfxCertificate -Cert $cert -FilePath .\packaging\certs\devcert.pfx -Password $password
$cert.Thumbprint
```

把证书加入本机受信任根（需要管理员，一次即可）：

```powershell
$thumbprint = "<上一步的 Thumbprint>"
$cert = Get-Item "Cert:\CurrentUser\My\$thumbprint"
$store = New-Object System.Security.Cryptography.X509Certificates.X509Store("Root", "LocalMachine")
$store.Open("ReadWrite")
$store.Add($cert)
$store.Close()
```

> `AppxManifest.xml` 里的 `Publisher` 必须与证书 Subject 完全一致，默认是 `CN=NeoApeRadar Dev`。改 Publisher 时同步改证书与脚本参数。

## 2. 构建并签名

```powershell
# 先构建前端与 Rust（脚本内部会调用 pnpm tauri build --no-bundle）
.\packaging\pack-msix.ps1 `
  -Version 0.1.0 `
  -CertThumbprint "<thumbprint>"
```

或使用 PFX：

```powershell
.\packaging\pack-msix.ps1 -Version 0.1.0 `
  -PfxPath .\packaging\certs\devcert.pfx -PfxPassword "<password>"
```

产物：

```text
packaging/msix-output/NeoApeRadar_0.1.0.0_x64.msix
```

脚本会：

1. 调用 `pnpm tauri build --no-bundle`；
2. 暂存 `target/release/neoradar.exe`（Cargo workspace 根目录；脚本同时兼容 `src-tauri/target/release`）+ `Assets`；
3. 用 `AppxManifest.xml` 模板替换 Identity / Publisher / Version；
4. `makeappx pack`；
5. 可选 `signtool sign`（SHA256 + 时间戳）。

MSIX 的版本号必须是四段（`0.1.0` → `0.1.0.0`），升级时必须递增。

## 3. 安装

```powershell
Add-AppxPackage .\packaging\msix-output\NeoApeRadar_0.1.0.0_x64.msix
```

或双击 `.msix`。安装后从开始菜单启动。卸载：

```powershell
Get-AppxPackage -Name Joxos.NeoApeRadar | Remove-AppxPackage
```

## 4. App Installer 自动更新（侧载）

把 `NeoApeRadar_<version>_x64.msix` 与生成的 `NeoApeRadar.appinstaller` 上传到同一个 HTTPS 静态目录，然后访问 `.appinstaller` 的 URL 安装（不要直接双击 `.msix`，否则不会绑定更新源）。

```powershell
.\packaging\pack-msix.ps1 -Version 0.1.1 `
  -CertThumbprint "<thumbprint>" `
  -UpdateBaseUrl "https://example.com/neoradar"
```

`NeoApeRadar.appinstaller` 使用 `OnLaunch` 检查、`HoursBetweenUpdateChecks="0"`，每次启动检查；新版本必须保持相同的 Identity / Publisher。

## 5. 数据与虚拟化

侧载版通过 manifest 关闭了 AppData / 注册表写入虚拟化：

```xml
<desktop6:FileSystemWriteVirtualization>disabled</desktop6:FileSystemWriteVirtualization>
<desktop6:RegistryWriteVirtualization>disabled</desktop6:RegistryWriteVirtualization>
```

这样 `%LOCALAPPDATA%\NeoApeRadar` 是真实目录。它依赖 `runFullTrust` + `unvirtualizedResources`（受限能力），**只适合侧载**。如果以后上架 Microsoft Store：

- 删除 `unvirtualizedResources` 与两个 virtualization 元素；
- 改用 `ApplicationData.Current.LocalFolder` 或包内 AppData 路径；
- 由 Store 签名与更新，不再使用 `.appinstaller`；
- 重新验证启动任务（`windows.startupTask`）。

## 6. 当前已生成的签名包（2026-11-15）

- 文件：`packaging/msix-output/NeoApeRadar_0.1.0.0_x64.msix`
- 证书：`Cert:\CurrentUser\My` 中的自签证书，Subject `CN=NeoApeRadar Dev`，EKU Code Signing；`signtool` SHA256 签名（无时间戳）。
- 证书 Subject 与 `AppxManifest.xml` 的 `Publisher` 一致。

### 信任证书（管理员一次）

```powershell
$cert = Get-ChildItem Cert:\CurrentUser\My |
    Where-Object { $_.Subject -eq 'CN=NeoApeRadar Dev' } |
    Select-Object -First 1
New-Item -ItemType Directory -Force .\packaging\certs | Out-Null
Export-Certificate -Cert $cert -FilePath .\packaging\certs\NeoApeRadar-Dev.cer
Import-Certificate -FilePath .\packaging\certs\NeoApeRadar-Dev.cer `
    -CertStoreLocation Cert:\LocalMachine\Root
```

没有管理员权限时，可以把证书放到 `Cert:\CurrentUser\Root`；部分 Windows 版本只接受机器级信任，安装会报证书链错误。

### 安装 / 卸载

```powershell
Add-AppxPackage .\packaging\msix-output\NeoApeRadar_0.1.0.0_x64.msix
Get-AppxPackage -Name Joxos.NeoApeRadar | Remove-AppxPackage
```

也可以直接运行 `target\release\neoradar.exe`，不依赖 MSIX；两者都会使用 `%LOCALAPPDATA%\NeoApeRadar`。

## 7. 当前已知限制

- 自签证书未受信任时，双击 MSIX 会报“证书链不受信任”；按第 1 步信任。
- 未签名 MSIX 无法安装（Windows 会拒绝包含 exe 的未签名包），必须先签名（或让 Store 签）。
- 当前真实 replay / WG Public / Vortex 链路已接入；样例对局来自真实回放，可用 `cargo run -p neoradar --example generate_sample -- <path-to.wowsreplay>` 重新生成。
- `makeappx` 的 manifest 校验很严格；改动 XML 后先跑 `pack-msix.ps1 -SkipBuild` 验证。
