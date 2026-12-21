# 30 — 离线测试红线与验收要求

## 离线测试红线

- **禁止** 在测试中发起真实网络请求
- **禁止** 在测试中访问外部数据库 / 第三方服务
- **禁止** 在测试中读取真实密钥 / 凭证
- 所有外部依赖必须 Mock / Stub / Fixture

## 测试分层

| 层级 | 范围 | 运行频率 |
|------|------|----------|
| 单元测试 | 单个函数/类 | 每次提交 |
| 集成测试 | 模块间协作 | 每次合并 |
| 端到端测试 | 完整流程 | 发布前 |

## 验收要求

1. 新代码必须有对应测试，覆盖率不低于 <!-- TODO -->%
2. 切片完成前必须跑通全部测试：`pytest` / `cargo test` / `npm test`
3. 测试失败时禁止提交，须修复后重跑
4. 测试文件命名：`test_<模块名>.py` / `<模块名>.test.ts` / `mod.rs` 内 `#[test]`

## 运行命令

```bash
# Python
conda run -n the-wide-world pytest

# Rust
cargo test

# Node.js
npm test
```

## Slice 1 验收标准（定稿）

1. 每次交付必须通过以下命令，且零警告、零失败：
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test`
2. 必须包含**不变量检查（Invariants）**：
   - **白银总量绝对守恒**：`silver_civil + silver_gov + silver_bandit` 在每步结算前后恒定（任何白银转移必须配平）。
   - **所有数值非负**：任何结算后不得出现负数人口 / 粮食 / 白银。
   - **`unrest_bp` 区间**：始终满足 `0..=10_000`。
3. 必须包含**精确到个位数的黄金基准单元测试（Golden Benchmarks）**：见 `docs/spec.md` 中的两个用例，输出逐字段精确比对，个位不容差。
