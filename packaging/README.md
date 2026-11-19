# MSIX 打包与侧载

目标：把 Tauri 构建出的 `neoradar.exe` 包成可安装、可原地升级的 MSIX（侧载 + App Installer），不依赖 NSIS/MSI。

## 0. 包身份：升级的硬约束

MSIX 的“同一个应用”由 **包族名（Package Family Name）** 决定，而包族名由 `Identity Name + Publisher` 共同决定。只要其中任意一个变了，新包就不是旧包的升级，而是另一个应用。

当前身份固定为：

| 项 | 值 |
| --- | --- |
| `Identity Name` | `Joxos.NeoRadar` |
| `Publisher` | `CN=NeoRadar Dev` |
| `PublisherDisplayName` | `Joxos` |
| `Application Id` | `NeoRadar` |
| 包族名 | `Joxos.NeoRadar_<publisher hash>` |

发布后**不要**再改 `Identity Name` 或 `Publisher`。改名、换证书 Subject、换签名主体，都会让老用户的“更新”变成并排安装。

> 这是首个公开发布版本，不存在需要迁移的旧用户数据或旧包升级路径。从本版开始冻结上面的身份；后续版本只递增版本号。

## 1. 生成并信任自签证书（一次性）

发布机只需生成一次；后续版本复用同一个证书（或 Subject 相同、受同一信任根签发的证书）。

```powershell
New-Item -ItemType Directory -Force .\packaging\certs | Out-Null
$cert = New-SelfSignedCertificate `
  -Type Custom `
  -Subject "CN=NeoRadar Dev" `
  -KeyUsage DigitalSignature `
  -KeyExportPolicy Exportable `
  -FriendlyName "NeoRadar Dev" `
  -CertStoreLocation "Cert:\CurrentUser\My" `
  -NotAfter (Get-Date).AddYears(5) `
  -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")

Export-Certificate -Cert $cert -FilePath .\packaging\certs\NeoRadar-Dev.cer | Out-Null

# 备份私钥（可选；换机器/换证书时用得到，PFX 不要入库）
$password = Read-Host -AsSecureString "PFX password"
Export-PfxCertificate -Cert $cert -FilePath .\packaging\certs\NeoRadar-Dev.pfx -Password $password

$cert.Thumbprint
```

把 `.cer` 放到安装机的受信任根（管理员一次）：

```powershell
$thumbprint = "<上一步的 Thumbprint>"
$cert = Get-Item "Cert:\CurrentUser\My\$thumbprint"
$store = New-Object System.Security.Cryptography.X509Certificates.X509Store("Root", "LocalMachine")
$store.Open("ReadWrite")
$store.Add($cert)
$store.Close()
```

> `AppxManifest.xml` 的 `Publisher` 必须与证书 Subject 完全一致，默认 `CN=NeoRadar Dev`。没有管理员权限时可试用 `Cert:\CurrentUser\Root`；本机实测该方式仍会让 `Add-AppxPackage` 报 `0x800B0109`（根证书不受信任），**MSIX 首次安装需要把证书放到 `LocalMachine\Root`（管理员）**，或改用受信任 CA 签发的证书。首次信任完成后，后续同 Subject、同 Identity 的更新不需要再次信任。
>
> 自签证书换 Subject 等于换 Publisher，会打断原地升级。要换证书时，保持 Subject 不变并让安装机重新信任新证书；更稳妥的做法是改用受信任 CA 签发的代码签名证书。

## 2. 构建并签名

```powershell
# 自动进入 VS Dev Shell、构建 exe、打包并签名
.\packaging\pack-msix.ps1 -Version 0.1.0 `
  -CertThumbprint "<证书指纹>" `
  -UpdateBaseUrl "https://example.com/neoradar"

# 或使用 PFX
.\packaging\pack-msix.ps1 -Version 0.1.0 `
  -PfxPath .\packaging\certs\devcert.pfx -PfxPassword "<password>" `
  -UpdateBaseUrl "https://example.com/neoradar"

# exe 已经构建好时，只重新打包
.\packaging\pack-msix.ps1 -Version 0.1.0 `
  -CertThumbprint "<证书指纹>" -SkipBuild -UpdateBaseUrl "https://example.com/neoradar"
```

产物：

```text
packaging/msix-output/NeoRadar_0.1.0.0_x64.msix
packaging/msix-output/NeoRadar.appinstaller
```

脚本会：

1. 校验版本格式、与 `tauri.conf.json` 的版本同步、五个 MSIX 图标资源存在；
2. 调用 `pnpm tauri build --no-bundle`（`-SkipBuild` 时跳过）；
3. 暂存 `target/release/neoradar.exe` + `Assets\*.png`；
4. 用 `AppxManifest.xml` 模板替换 Identity / Publisher / Version；
5. `makeappx pack`；
6. `signtool sign`（SHA256；默认带 RFC3161 时间戳）；
7. 校验签名证书 Subject 与 `Publisher` 一致；证书未受信任时给出警告；
8. 提供 `-UpdateBaseUrl` 时生成 `.appinstaller`。

### 版本与时间戳

- MSIX 版本必须是四段（`0.1.0` → `0.1.0.0`），且**严格大于**已安装版本。升级前先把 `apps/desktop/src-tauri/tauri.conf.json`、`Cargo.toml`、`package.json` 的版本同步到同一个三段版本，脚本会检查并警告不一致。
- 签名默认带时间戳；没有时间戳的包在证书过期后不能再安装/更新。时间戳服务器不可达时可加 `-NoTimestamp` 先签名，但发布包应尽量带上时间戳。
- `-SkipSign` 只用于本地检查包结构；Windows 拒绝安装未签名且含 exe 的 MSIX。

## 3. 安装

```powershell
Add-AppxPackage .\packaging\msix-output\NeoRadar_0.1.0.0_x64.msix
```

或双击 `.msix`。安装后从开始菜单启动。卸载：

```powershell
Get-AppxPackage -Name Joxos.NeoRadar | Remove-AppxPackage
```

> 直接双击 `.msix` 不会绑定更新源；以后只能手动下载新包覆盖安装（同 Identity/Publisher、版本更高时仍是原地升级）。要自动更新，请用下一节的 `.appinstaller` 安装。

## 4. App Installer 自动更新（侧载）

把 `NeoRadar_<version>_x64.msix` 与生成的 `NeoRadar.appinstaller` 上传到**同一个 HTTPS 静态目录**，然后访问 `.appinstaller` 的 URL 安装。更新目录和 URL 发布后应保持稳定。

`NeoRadar.appinstaller` 当前配置：

```xml
<OnLaunch HoursBetweenUpdateChecks="0" ShowPrompt="true" UpdateBlocksActivation="false" />
```

实际体验：

- 每次启动检查一次更新（`0` 小时）；发现新版本时弹提示。
- 用户可以选择“稍后”，旧版本继续可用（`UpdateBlocksActivation="false"`）；下次启动会再检查。
- 更新是**完整 MSIX 下载**（当前约 5 MB），没有增量包/差分下载；对这个小体量应用足够。
- 更新包必须同 Identity / Publisher、版本更高、签名可验证；否则 App Installer 会报身份或版本不匹配，不会替换已安装版本。
- 应用运行时更新可能要求关闭/重启应用；未保存的会话状态不会自动迁移。
- 用户数据在 `%LOCALAPPDATA%\NeoRadar`，升级不会删除；卸载 MSIX 默认也不会主动删除该真实目录。
- 更新源必须是 HTTPS；脚本会拒绝 `http://` 或本地路径。静态服务器把 `.appinstaller` 以 `application/appinstaller`（或 `application/xml`）、`.msix` 以 `application/msix`（或 `application/octet-stream`）返回，并保持 URL 稳定。

### 发布检查清单

1. 同步版本号（`tauri.conf.json` / `Cargo.toml` / `package.json`），MSIX 版本高于线上版本。
2. `pwsh -NoProfile -File .\packaging\pack-msix.ps1 -Version <新版本> -CertThumbprint <指纹> -UpdateBaseUrl <稳定 HTTPS 目录>`。
3. 检查签名 Subject 仍是 `CN=NeoRadar Dev`，且时间戳存在。
4. 把新的 `.msix` 和 `.appinstaller` 上传到同一目录；不要改 `.appinstaller` 的 URL。
5. 用**上一版**安装的机器启动一次，确认弹更新、更新后版本变化、`%LOCALAPPDATA%\NeoRadar` 数据仍在。
6. 在干净机器上用新的 `.appinstaller` URL 做一次全新安装。

## 5. 数据与虚拟化

侧载版通过 manifest 关闭 AppData / 注册表写入虚拟化：

```xml
<desktop6:FileSystemWriteVirtualization>disabled</desktop6:FileSystemWriteVirtualization>
<desktop6:RegistryWriteVirtualization>disabled</desktop6:RegistryWriteVirtualization>
```

这样 `%LOCALAPPDATA%\NeoRadar` 是真实目录。它依赖 `runFullTrust` + `unvirtualizedResources`（受限能力），**只适合侧载**。如果以后上架 Microsoft Store：

- 删除 `unvirtualizedResources` 与两个 virtualization 元素；
- 改用 `ApplicationData.Current.LocalFolder` 或包内 AppData 路径；
- 由 Store 签名与更新，不再使用 `.appinstaller`；
- 重新验证启动任务（`windows.startupTask`）。

## 6. 当前签名包（2026-11-19）

- 文件：`packaging/msix-output/NeoRadar_0.1.0.0_x64.msix`
- 证书：`Cert:\CurrentUser\My`，Subject `CN=NeoRadar Dev`，EKU Code Signing，有效期至 2031-11-19；指纹 `D2D462B61B33B7FBB8D01182F860A19B91089222`（以本机 `Get-ChildItem Cert:\CurrentUser\My` 为准）。
- 证书 Subject 与 `AppxManifest.xml` 的 `Publisher` 一致。
- 公钥证书：`packaging/certs/NeoRadar-Dev.cer`（`certs/` 被 .gitignore 忽略，发布时单独分发）。
- 签名带 DigiCert 时间戳。
- 当前目录**没有** `NeoRadar.appinstaller`：本次打包未传真实的 `-UpdateBaseUrl`。需要自动更新时，按第 4 节用正式 HTTPS 目录重新生成。

### 安装 / 卸载

```powershell
Add-AppxPackage .\packaging\msix-output\NeoRadar_0.1.0.0_x64.msix
Get-AppxPackage -Name Joxos.NeoRadar | Remove-AppxPackage
```

也可以直接运行 `target\release\neoradar.exe`，不依赖 MSIX；两者都会使用 `%LOCALAPPDATA%\NeoRadar`。

## 7. 当前已知限制

- 自签证书未受信任时，双击 MSIX 会报“证书链不受信任”；按第 1 步信任。
- 未签名 MSIX 无法安装（Windows 会拒绝包含 exe 的未签名包），必须先签名（或让 Store 签）。
- 启动任务 `NeoRadarStartup` 在 manifest 中默认关闭；当前代码也没有启用它。
- 当前真实 replay / WG Public / Vortex 链路已接入；样例对局来自真实回放，可用 `cargo run -p neoradar --example generate_sample -- <path-to.wowsreplay>` 重新生成。
- `makeappx` 的 manifest 校验很严格；改动 XML 后先跑 `pack-msix.ps1 -SkipBuild` 验证。
