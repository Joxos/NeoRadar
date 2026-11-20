# neoradar-providers

NeoRadar 的外部统计源适配层：实现 `application::StatsProvider`，通过可替换的 HTTP transport 访问 WG Public 和 Vortex。

## 职责

- 将战场参与者按服务器/阵营分组，逐个账号拉取账号、舰船和军团统计。
- 提供 WG Public 实现、Vortex 实现，以及“WG 失败后尝试 Vortex”的 fallback。
- 统一传输层：代理、超时、限速、重试、429/5xx 退避、User-Agent。
- 把外部 JSON 的缺失/空值转换成领域 `StatValue` 的三态，而不是伪造 0。
- 通过 `ProgressSink` 报告已处理的参与者数量。

## 模块

| 文件 | 职责 |
| --- | --- |
| `common.rs` | URL 构建、JSON 解析、`StatValue` 转换、参与者分组 |
| `http.rs` | `HttpTransport` 端口、`ReqwestTransport`、限速器、重试/退避 |
| `wg.rs` | WG Public API；账号/军团/舰船 PvP、solo/div2/div3 统计 |
| `vortex.rs` | Vortex API；RU/CN 必需的数据源，额外提供 mastery/MOE 字段 |
| `fallback.rs` | `FallbackStatsProvider`：主源失败后尝试备源 |
| `lib.rs` | 公共导出和 WG Public app id |

## 关键约束

- 所有网络访问都走 `HttpTransport`；provider 本身不直接创建 `reqwest::Client`，测试可以注入 fake transport。
- `ReqwestTransport` 的限速器是每个 transport 实例一个，重试只对 429/5xx 和请求错误生效；4xx 直接失败。
- 所有 HTTP 请求默认带 `NeoRadar/<Cargo version>` User-Agent。
- WG Public 不支持 CN/RU 统计；这两区需要 Vortex。`Server::is_vortex_required()` 由上层决定数据源。
- `group_participants` 的约定是：配置了副服务器时，友方走主服务器，敌方走副服务器；没有副服务器时全部走主服务器。
- 外部字段缺失时用 `StatValue::Unavailable`；玩家隐藏时由上层/数据源语义决定 `Hidden`，不要用 `-1` 或 `0` 冒充。
- `FETCH_CONCURRENCY = 4` 只控制同时在途的账号请求；实际请求间隔仍由 transport 的限速器控制。

## 依赖边界

```text
providers ──> application ──> domain
```

不依赖 infrastructure 或 Tauri。网络传输可替换，便于离线测试。

## 测试与诊断

```powershell
cargo test -p neoradar-providers
cargo run -p neoradar-providers --example live_probe
cargo run -p neoradar-providers --example live_vortex_probe
```

`tests/providers.rs` 使用 fake transport 验证请求/分组/重试；live examples 需要真实网络和账号参数，只用于本地诊断。

## 非目标

- 不解析 replay 或游戏文件；
- 不读写设置/关注名单（参数由桌面壳注入）；
- 不包含 UI、Tauri 命令或缓存层。
