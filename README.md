# task-tui

基于 [Taskwarrior](https://taskwarrior.org) 的仪表盘式终端界面，设计灵感来自 [lazygit](https://github.com/jesseduffield/lazygit)。

## 界面预览

```
 task-tui │ work.backend                                        [+子项目]
┌─ 项目 ───────────────┐┌─ 任务 ──────────────────────────────┐┌─ 详情 ──────────────┐
│ ▼ personal  3p ░░░░░ ││ ● 4 待办  ✔ 2 完成  ⚠ 1 逾期       ││ 修复登录 bug        │
│   ▶ health  1p █░░░░ ││                                     ││                     │
│ ▼ work      7p ██░░░ ││ ○ 修复登录 bug           OVERDUE    ││ 状态     pending    │
│   ▼ backend 4p ██░░░ ││   ╰─ ○ 编写单元测试        8.2     ││ 项目     work.ba... │
│     api     2p █████ ││ ○ 重构认证模块              5.1     ││ 紧迫度   15.20      │
│     auth    2p ██░░░ ││ ○ 更新 API 文档             2.3     ││ 截止     2026-05-20 │
│   ▶ frontend 3p █░░░░││ ✔ 搭建 CI 流水线                    ││                     │
│                      ││                                     ││ 依赖于：            │
│                      ││                                     ││  ⬆ 编写单元测试     │
└──────────────────────┘└─────────────────────────────────────┘└─────────────────────┘
 [e/u] 移动  [Tab] 切换面板  [Enter] 展开  [a] 添加  [d] 完成  [x] 删除  [r] 刷新
```

## 功能特性

- **项目树**：点分隔层级（如 `work.backend.api`）转为可展开/折叠的树状结构，每节点显示任务计数、完成进度条和逾期警告
- **任务列表**：依赖链层级缩进（`╰─` 前缀），按紧迫度颜色区分，顶部显示状态统计摘要
- **任务详情**：完整元数据展示，包含依赖链和子任务列表
- **快速添加**：按 `a` 进入输入模式，新任务自动归属当前选中项目
- **Tokyo Night**：使用官方 hex 色值直接通过 `Color::Rgb` 渲染，颜色精准
- **直接读文件**：解析 `pending.data` / `completed.data`，浏览时无需调用 `task` CLI（写操作仍需要）

## 环境要求

- Rust 1.75+（推荐通过 [rustup](https://rustup.rs) 安装）
- Taskwarrior 3.x，数据目录位于 `~/.local/share/task/` 或 `~/.task/`

## 安装

```bash
git clone <仓库地址>
cd task-tui
cargo build --release

# 二进制位于 ./target/release/task-tui
# 可选：安装到系统路径
cp target/release/task-tui ~/.local/bin/
```

## 快捷键

| 按键 | 操作 |
|------|------|
| `e` / `↓` | 向下移动 |
| `u` / `↑` | 向上移动 |
| `E` / `U` | 向下 / 向上翻页 |
| `g` / `G` | 跳到顶部 / 底部 |
| `Tab` | 焦点切换到下一面板 |
| `Shift+Tab` | 焦点切换到上一面板 |
| `Enter` / `Space` | 展开 / 折叠项目节点 |
| `a` | 添加任务到当前项目 |
| `d` | 将选中任务标记为完成 |
| `x` | 删除选中任务 |
| `c` | 切换显示已完成任务 |
| `s` | 切换是否包含子项目任务 |
| `r` | 从磁盘重新加载数据 |
| `?` | 显示 / 隐藏帮助弹窗 |
| `q` / `Ctrl-C` | 退出 |

## 数据目录解析顺序

1. `$TASKDATA` 环境变量（最高优先级）
2. `~/.local/share/task/`（XDG 标准路径）
3. `~/.task/`（旧版回退）

如需指定非标准路径：

```bash
TASKDATA=/path/to/task/data task-tui
```

## 项目结构

```
src/
├── main.rs                # 程序入口、终端初始化、主事件循环
├── data/
│   ├── mod.rs             # 数据层公共 API
│   ├── task.rs            # Task 结构体及派生字段
│   ├── project.rs         # 项目树构建与统计聚合
│   └── parser.rs          # Taskwarrior 数据文件解析器
├── app/
│   ├── mod.rs             # 应用状态层公共 API
│   ├── state.rs           # AppState：全部运行时状态与操作方法
│   ├── actions.rs         # Action 枚举
│   └── keybindings.rs     # 按键 → Action 映射表
└── ui/
    ├── mod.rs             # UI 层公共 API
    ├── theme.rs           # Tokyo Night 色板与预置样式
    ├── layout.rs          # 顶层布局组合
    ├── project_panel.rs   # 左侧：项目树面板
    ├── task_panel.rs      # 中间：任务列表面板
    ├── detail_panel.rs    # 右侧：任务详情面板
    ├── status_bar.rs      # 底部：状态栏与快速输入
    └── help_popup.rs      # 弹窗：快捷键帮助
```

## 已知问题 / 路线图

- [ ] 展开/折叠状态跨会话持久化
- [ ] 跨项目全局模糊搜索（`/`）
- [ ] 行内任务编辑（`k`）
- [ ] 截止日期迷你日历视图
- [ ] 鼠标支持
- [ ] 配置文件（自定义键位与颜色）
