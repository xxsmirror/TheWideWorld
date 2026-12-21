# AGENT.md — 协作入口

> **唯一协作入口**。所有 AI Agent / 开发者必须先阅读本文件，再按索引进入对应规则文件。

## 规则文件索引

| 编号 | 文件 | 职责 |
|------|------|------|
| 00 | `docs/rules/00-project-context.md` | 项目背景、目标与运行环境 |
| 10 | `docs/rules/10-architecture.md` | 架构分层、目录职责与机制/策略分离 |
| 20 | `docs/rules/20-coding-standards.md` | 编码标准、错误处理与优雅退出 |
| 30 | `docs/rules/30-testing.md` | 离线测试红线与验收要求 |
| 40 | `docs/rules/40-security.md` | 安全护栏与密钥/隐私管理 |

## 关键指针

- **当前开发任务、数据契约与切片边界** → 详见 `docs/spec.md`
- **进度交接** → 详见 `HANDOFF.md`

## 铁律

1. **每次只执行当前指定的单个切片**，严禁越界修改未授权目录。
2. **切片完成后必须跑通测试**（见 `docs/rules/30-testing.md`）。
3. 修改任何规则文件前，须在 `HANDOFF.md` 中记录变更原因。
