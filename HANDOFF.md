# HANDOFF.md — 跨窗口进度交接

> 每次会话结束前必须更新本文件，确保下一个窗口可无缝接续。

## 当前状态

- **最后更新时间**：2026-12-24
- **当前切片**：S3（chronicle 五十年随机社会压力测试 + 史官小传 + 种子控制）— **已完成**
- **整体进度**：4/4 切片完成（S1 宏观闭环、S2 Agent Core v0.1、S2B world 十年纪事、S3 chronicle 五十年压力测试）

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
- [x] 2026-12-23 — **Slice 2 Agent Core v0.1 精准修复完成（5 项全部落地）**：
  - 稀疏信息分发：军伍圈（深夜运粮+同袍被押+高代价护民）vs 百姓圈（深夜运粮+灾年加税+公开抗税），消灭上帝视角
  - 专属解释池：每种 ObservationKind 绑定 2~3 个语义合理的 InterpretationKind，新增 PoliticalPurge/LawfulArrest/StagedShow/RisingRevolt/IsolatedNoise
  - 连续权重打分：洞察提升正确解释权重，防御偏见 `(defense-50)/2`，目标立场 `goal_interp_bias`，消灭 insight>=50 一刀切
  - 承诺锁真考验：SellOutComrade 加入动作池，违反 NeverBetrayComrade/NeverHarmInnocent 直接拦截，备注打印 `[承诺锁拦截: ...]`
  - 对手预演真算数：preview_adjusts_risk 读取目标角色 insight/warmth/hope，算出识破反噬概率与惩罚，乙预演目标戊风险+26
  - 防御滞后真松动：戊防御 85→78（第一次收到高代价真诚证据），阶段二 78→78（已有证据不再降），update_defense 阶梯式
  - 集体预期动态计算：从 1000bp 基础值 + 信号数量×3000 + 观念权重推算，戊 4000bp、己 6000bp（阶段二 10500bp）
  - RescueAlly 收益封顶：warmth×50% + commitment_bonus(30)，对毫无牵挂的孤独者收益极低
  - VerifyInPerson 风险修正：social_access<30 时 +40 物理风险，己（底层百姓）无法负担查证
  - 事件二三阶段因果回灌：phase1 行动 → new_facts → 按圈层灌入 info_space → update_defense → phase2 重新决策
  - changed_notes 报告防御/集体预期变化：甲 30→23、乙 20→13、戊 85→78、己 40→33、集体预期 4000→7000/6000→10500bp
  - 3 项拔线测试全部 PASS：甲洞察 88→20、己观念+信号开/关、乙谋略 88→20
  - 验收：cargo test 9/9 全绿、clippy 零警告、lab 完整输出含阶段一二+changed_notes+拔线表
  - 重构替换旧 `drama.rs` 草稿为 `agent_v01.rs`：观察与解释分离（ObservationKind/InterpretationKind）、纯数据驱动观念（IdeaDef 3 接口）、通用机制封装（insight/acumen 正交脑力、承诺锁退路防御心态）
  - 通用决策引擎 `generate_candidates()`：从 info_space 卡片生成候选动作，统一算账 `net = goal_gain - physical_risk - social_cost - identity_cost`，承诺锁非补偿性拦截
  - 1 步对手预演：`acumen >= 70` 且评估 Playbook 时触发，预测目标反应并折算物理风险
  - 6 种大脑对照实验：甲(高洞察低谋略护亲)、乙(低洞察高谋略夺权)、丙(高洞察高谋略持正)、丁(中洞察强承诺持正)、戊(高防御求存)、己(内化观念破序)
  - 3 项拔线测试全部 PASS：甲洞察力 88→20、己观念/信号开/关、乙谋略 88→20
  - `crates/sim_cli`：新增 `cargo run -p sim_cli -- lab` 子命令，打印 6 人决策实录 + 拔线对照表
  - 验收：`cargo clippy --workspace --all-targets -- -D warnings` 零警告；`cargo test --workspace` 9 个测试全绿；`cargo run -p sim_cli -- lab` 完整输出；Slice 1 原有测试不破坏
- [x] 2026-12-23 — **Slice 2B world 十年郡县纪事完成**：
  - `crates/sim_core/src/world_drama.rs`：新增 `world_drama` 模块（ObsKind/InterpKind/ActionKind/Role/Commitment/IdeaStatus 枚举 + InfoCard/IdeaDef/Rel/Actor/Candidate/QuarterRecord/WorldReport 结构），全 i64、BTreeMap/Vec、零浮点、零 HashMap、零角色名/ID 剧情硬编码
  - 通用引擎：`interpret` 连续解释打分、`update_collective_support` 集体预期、`preview_target` 1 步主观对手预演、`idea_barrier_mod` 观念门槛修正、`evaluate` 统一动作评估（17 种动作按 `(net,gain,kind_str)` 降序，blocked_by 只记录不参选）
  - 纯数据驱动观念：`PeopleFirst`（民为贵）与 `KingSeed`（王侯将相宁有种乎）各通过 barrier/interp/signal_w 3 接口接入
  - 两阶段结算：阶段 1 按 ID 只读评估，阶段 2 按 ID 顺序执行（被下狱跳过非复仇、FrameRival 跳过已入狱目标、SellOutComrade 跳过已掌权/已出狱目标），末尾调用 Slice 1 `step` + 围城掉城防 + 白银守恒断言
  - `crates/sim_cli/src/main.rs`：新增 `cargo run -p sim_cli -- world` 子命令，输出大白话《青云郡十年纪事》（顶部阅读说明、太平季度自动折叠、关键决策两行呈现、底部十年结局卡片）
  - 新黄金测试 `test_world_drama_golden_and_silver_conserved`：确定性逐字段一致、每季白银 1_550_000、第 99 年末精确宏观与人物状态全部通过
  - 验收：`cargo clippy --workspace --all-targets -- -D warnings` 零警告；`cargo test --workspace` 11 个测试全绿；`cargo run -p sim_cli -- world` 完整输出；Slice 1 / Slice 2 原有代码与测试不破坏
- [x] 2026-12-24 — **Slice 3 chronicle 五十年随机社会压力测试完成**：
  - `crates/sim_core/src/chronicle.rs`：新增 `chronicle` 模块（内联 SplitMix64 `Rng`、`CRole`/`CCommit`/`CIdea`/`CStatus`/`CRel`/`Person`/`ChronicleReport`），全 i64、BTreeMap/Vec、零浮点、零 HashMap、零第三方新依赖、零角色名/ID 剧情硬编码
  - 纯数据驱动观念表 `idea_barrier`/`idea_signal_w` + 互斥约束（`KingSeed`↔`OrderFirst`）：`can_accept_idea`/`internalize_idea`/`hear_idea`
  - 随机 27 人初始生成（1 郡守+3 幕僚+3 书吏+5 军将+5 乡绅+10 游侠/寒士，年龄 20~50，3~5 条稀疏关系，身份统计微调，30% 承诺/42% 观念）+ 代际新陈代谢（活跃<26 补生 18~25 岁、45% 承祖姓 warmth=75 并继承对血仇 80% 仇恨）
  - 50 年天时周期（前 12 季平稳、40% 大旱 10~14 季 weather=4800、恢复期 28~48 季 20% 丰年）+ 郡守施政/狱中劫狱越狱/朝堂构陷/乡绅灾年/游侠刺恶起义/围城绝境冲阵破城易主，末尾复用 Slice 1 `step` 并每季校验白银守恒
  - 大白话史官 `render_chronicle`：三块输出《五十年压力体检单》《青云郡五十年大事年表》《三位风云人物小传》（按 `drama_score` 取前 3）
  - `crates/sim_cli/src/main.rs`：新增 `cargo run -p sim_cli -- chronicle [--seed <N>]` 子命令（省略 `--seed` 默认 1）
  - 3 个新测试：`test_chronicle_deterministic_same_seed`、`test_chronicle_different_seeds_diverge`、`test_chronicle_50y_stress_invariants`（seed 1..=5 × 200 季 = 1000 季度，每季白银 `1_550_000`、无互斥观念并存、最终人口 >500、至少 3 位小传）
  - 验收：`cargo clippy --workspace --all-targets -- -D warnings` 零警告；`cargo test --workspace` 13 个测试全绿；`chronicle --seed 1/2` 完整输出；Slice 1 / Slice 2 / world 原有代码与测试不破坏

## 阻塞项

- [ ] <!-- TODO -->

## 下步指令

1. **Slice 1 + Slice 2 + Slice 2B + Slice 3 均已完成**，全部切片交付完毕。
2. 如需继续开发，按 `docs/spec.md` 中任务清单执行（当前无待办切片）。
3. 所有代码已就绪，可直接进入下一切片或新需求。

## 技术要点记录

- **白银守恒验证**：初始 1,550,000，最终 1,550,000，守恒检查 PASS
- **黄金基准测试**：用例 1（太平丰年）与用例 2（大旱危机）均逐字段精确通过
- **100 年风洞测试**：连续 400 季度，每 80 季度穿插 12 季度大旱（weather_bp=5500, tax_grain_bp=3500），白银绝对守恒、无负数、人口未归零崩溃
- **戏剧实验模块**：16 季度大旱碰撞，6 名角色跑同一套通用引擎，确定性测试通过，白银守恒 PASS
- **关键发现**：初始状态 P=8000/G=400/B=100，在 100 年模拟中人口增长至 10000（土地承载上限），山贼快速消散至 3 人，系统进入稳定平衡态
- **戏剧引擎关键设计**：信息空间约束（角色只能使用自己 info_space 里的卡片生成候选动作）+ 通用打分器（收益 − 风险阻力 − 社交阻力 − 心理阻力），零角色 ID/名字硬编码
- **Agent Core v0.1 关键设计**：观察与解释分离（InfoCard 拆分 ObservationKind/InterpretationKind）+ 纯数据驱动观念（IdeaDef 3 接口：normative_barrier_mods / interp_prior_mods / collective_signal_weight）+ 统一算账公式（net = goal_gain - physical_risk - social_cost - identity_cost）+ 承诺锁非补偿性拦截 + 1 步对手预演（acumen >= 70 触发）
- **拔线测试关键发现**：洞察力影响解释准度（甲 88→20 从"亲自查证"分叉到"护亲避险"）；观念+公开信号共同驱动集体预期（己有观念+有信号选"借机号召反抗"，无信号或无观念选"亲自查证"）；谋略决定能否有效执行复杂招式（乙 88→20 从"借刀诬陷"分叉到"隐忍观望"）
- **Slice 2B world 关键设计**：把活人大脑接进宏观引擎——每季先广播宏观态势卡片（旱灾/山贼/城防/抗税）再两阶段结算；InfoCard 用 `BTreeMap<(ObsKind,u64),InfoCard>` 去重并软上限 16 张；观念 PeopleFirst/KingSeed 通过 barrier/interp/signal_w 三接口接入；`evaluate` 统一 17 种动作打分，blocked_by 底线拦截只记录不参选；末尾复用 Slice 1 `step` 宏观结算 + 围城掉城防 + 白银守恒断言
- **Slice 2B 黄金发现**：第 92 年陆沉狱中复仇格杀郡守陆严、留下"弑父/弑主之疤"流亡，沈默接任郡守；第 99 年末百姓 2961、郡兵 148、白银守恒 PASS；秦霜/谢铮心防归零，沈默百姓口碑 -28
- **Slice 3 chronicle 关键设计**：内联 SplitMix64（零第三方依赖）驱动 27~30 名随机人物 50 年（200 季度）生老病死与代际传承；纯数据驱动观念表 + `KingSeed`↔`OrderFirst` 互斥约束；思潮沿 `warmth>=35` 温情边传播（旱/民怨≥2500 时 `Heard→Internalized`）；郡守施政/劫狱越狱/朝堂构陷/乡绅灾年/游侠刺恶起义/围城绝境冲阵全通用引擎零角色名硬编码；每季复用 Slice 1 `step` 并严格校验白银 `1_550_000` 守恒
- **Slice 3 史官输出**：三块大白话——《五十年压力体检单》（旱灾/围城/冲阵/逃官卷银/改朝换代/人口/山贼峰值/登场逝去/白银守恒 PASS）、《青云郡五十年大事年表》（按年份）、《三位风云人物小传》（按 `drama_score` 取前 3，逐位打印姓名/生死岁数/洞察谋略武勇/内化观念/民望/疤痕 + 完整人生节点）
- **Slice 3 验收**：`cargo clippy --workspace --all-targets -- -D warnings` 零警告；`cargo test --workspace` 13 个测试全绿（确定性 + 种子发散 + seed 1..=5 共 1000 季度不变量）；`chronicle --seed 1/2` 完整输出；Slice 1 / Slice 2 / world 原有代码与测试不破坏

