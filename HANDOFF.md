# HANDOFF.md — 跨窗口进度交接

> 每次会话结束前必须更新本文件，确保下一个窗口可无缝接续。

## 当前状态

- **最后更新时间**：2026-12-22
- **当前切片**：S1（单郡宏观闭环最小试验场）— 基线就绪，业务逻辑未开始
- **整体进度**：0/3 切片完成（文档定稿 + 空骨架就绪）

## 已完成

- [x] 2026-12-22 — 清理根目录 `hello_test/` 临时验机目录（确认已不存在）— 完成
- [x] 2026-12-22 — `docs/rules/10-architecture.md` 定稿：追加 Rust 模拟引擎核心红线（Cargo Workspace 分层、禁实体互引、禁 HashMap、i64 绝对确定性）— 完成
- [x] 2026-12-22 — `docs/rules/30-testing.md` 定稿：追加 Slice 1 验收标准（clippy -D warnings、cargo test、不变量检查、黄金基准）— 完成
- [x] 2026-12-22 — `docs/spec.md` 定稿：Slice 1 单郡宏观闭环最小试验场（CountyState 9 字段、8 常数、7 步结算、2 组黄金基准）— 完成
- [x] 2026-12-22 — 搭建 Rust Workspace 空骨架（零第三方依赖）：根 `Cargo.toml`、`crates/sim_core`（lib）、`crates/sim_cli`（bin，依赖 sim_core）— 完成
- [x] 2026-12-22 — `cargo test` 与 `cargo clippy --all-targets -- -D warnings` 验证空骨架编译通过 — 完成

## 阻塞项

- [ ] <!-- TODO -->

## 下步指令

1. 在 `crates/sim_core` 中实现 `CountyState`（9 个 `i64` 字段）与 `step` 季度推演函数（按 `docs/spec.md` 的 7 步顺序结算）— 涉及文件：`crates/sim_core/src/lib.rs` — 预期产出：可编译的纯函数推演
2. 在 `crates/sim_core` 中加入黄金基准单元测试（用例 1 / 用例 2 逐字段精确比对）与不变量检查（白银守恒、非负、unrest_bp 区间）— 涉及文件：`crates/sim_core/src/lib.rs`（`#[cfg(test)]`）— 预期产出：`cargo test` 全绿
3. 在 `crates/sim_cli` 中实现 100 年（400 季度）旱灾风洞 CLI — 涉及文件：`crates/sim_cli/src/main.rs` — 预期产出：可运行的风洞报表工具
