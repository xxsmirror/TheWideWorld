# HANDOFF.md — 跨窗口进度交接

> 每次会话结束前必须更新本文件，确保下一个窗口可无缝接续。

## 当前状态

- **最后更新时间**：2026-12-23
- **当前切片**：S1（单郡宏观闭环最小试验场）— **已完成**；戏剧实验模块 — **已完成**
- **整体进度**：1/3 切片完成 + 实验模块完成

## 已完成

- [x] 2026-12-22 — 清理根目录 `hello_test/` 临时验机目录（确认已不存在）— 完成
- [x] 2026-12-22 — `docs/rules/10-architecture.md` 定稿：追加 Rust 模拟引擎核心红线（Cargo Workspace 分层、禁实体互引、禁 HashMap、i64 绝对确定性）— 完成
- [x] 2026-12-22 — `docs/rules/30-testing.md` 定稿：追加 Slice 1 验收标准（clippy -D warnings、cargo test、不变量检查、黄金基准）— 完成
- [x] 2026-12-22 — `docs/spec.md` 定稿：Slice 1 单郡宏观闭环最小试验场（CountyState 9 字段、8 常数、7 步结算、2 组黄金基准）— 完成
- [x] 2026-12-22 — 搭建 Rust Workspace 空骨架（零第三方依赖）：根 `Cargo.toml`、`crates/sim_core`（lib）、`crates/sim_cli`（bin，依赖 sim_core）— 完成
- [x] 2026-12-22 — `cargo test` 与 `cargo clippy --all-targets -- -D warnings` 验证空骨架编译通过 — 完成
- [x] 2026-12-22 — **实现 Slice 1 核心逻辑**：
  - `crates/sim_core/src/lib.rs`：实现 `CountyState`（9 字段）、`step()` 函数（7 步严格顺序结算）、`assert_invariants()` 不变量校验函数
  - 实现 3 个单元测试：`test_golden_peaceful_quarter`（用例 1 精确断言）、`test_golden_drought_crisis`（用例 2 精确断言）、`test_100_year_wind_tunnel_invariants`（400 季度风洞测试）
  - `crates/sim_cli/src/main.rs`：实现 100 年旱灾风洞 CLI，输出每年摘要、关键时间点快照、统计汇总、白银守恒检查
- [x] 2026-12-22 — **验收通过**：
  - `cargo clippy --workspace --all-targets -- -D warnings` — 零警告通过
  - `cargo test --workspace` — 4 个测试全部通过（含新增 `test_bandit_cleanup_no_immortal_remnants`）
  - `cargo run -p sim_cli` — 成功运行，白银守恒检查 PASS
- [x] 2026-12-22 — **风洞修复 3 项**：
  1. 修复周期性大旱触发条件：改为 `quarter % 80 >= 40 && quarter % 80 < 52`（每 80 季度中第 40~51 季度）
  2. 修复"不死山贼"整数截断黑洞：`bandit_loss == 0 && G >= B` 时保底 `bandit_loss = 1`，同步更新 `docs/spec.md` 第 3 步规则
  3. 收紧表格列宽：去掉每行重复的 `白银总额` 列，避免终端折行
- [x] 2026-12-23 — **戏剧实验模块完成**：
  - `crates/sim_core/src/drama.rs`：新增微观人物推演模块（信息空间 InfoCard、烙印 Scar、角色 Role、人物 Character、动作 Action、打分器 ActionScore、戏剧状态 DramaState）
  - 通用决策引擎 `generate_candidates()`：无角色 ID/名字硬编码，按 info_space 卡片解锁候选动作，收益−三重阻力打分
  - 季度推演 `drama_step()`：两阶段结算（收集决策 → 按 ID 排序执行 → 调用 Slice 1 宏观引擎 → 传播信息卡片）
  - 场景初始化 `create_drama_scenario()`：青云郡第 90 年末状态 + 6 名纯参数角色
  - `crates/sim_cli/src/main.rs`：支持 `cargo run -p sim_cli -- drama` 命令，每季度打印宏观摘要 + 人物决策（主选 vs 弃次选 + 四项拆解）
  - 3 个新测试：`test_drama_deterministic_and_silver_conserved`（确定性与白银守恒）、`test_drama_characters_alive`、`test_drama_no_hardcoded_character_logic`
  - 验收：`cargo clippy --workspace --all-targets -- -D warnings` 零警告通过；`cargo test --workspace` 7 个测试全绿；`cargo run -p sim_cli -- drama` 16 季度完整输出

## 阻塞项

- [ ] <!-- TODO -->

## 下步指令

1. **Slice 1 + 戏剧实验模块均已完成**，下一步等待 Slice 2 任务分配
2. 如需继续开发，按 `docs/spec.md` 中 S2/S3 任务清单执行
3. 所有代码已就绪，可直接进入下一切片

## 技术要点记录

- **白银守恒验证**：初始 1,550,000，最终 1,550,000，守恒检查 PASS
- **黄金基准测试**：用例 1（太平丰年）与用例 2（大旱危机）均逐字段精确通过
- **100 年风洞测试**：连续 400 季度，每 80 季度穿插 12 季度大旱（weather_bp=5500, tax_grain_bp=3500），白银绝对守恒、无负数、人口未归零崩溃
- **戏剧实验模块**：16 季度大旱碰撞，6 名角色跑同一套通用引擎，确定性测试通过，白银守恒 PASS
- **关键发现**：初始状态 P=8000/G=400/B=100，在 100 年模拟中人口增长至 10000（土地承载上限），山贼快速消散至 3 人，系统进入稳定平衡态
- **戏剧引擎关键设计**：信息空间约束（角色只能使用自己 info_space 里的卡片生成候选动作）+ 通用打分器（收益 − 风险阻力 − 社交阻力 − 心理阻力），零角色 ID/名字硬编码

