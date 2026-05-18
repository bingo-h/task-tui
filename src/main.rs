//! task-tui — 基于 Taskwarrior 的仪表盘式终端界面
//!
//! 程序入口：负责终端初始化、数据加载、以及主事件循环。
//!
//! 架构概览：
//!   main.rs   → 终端生命周期管理 + 事件分发
//!   data/     → 读取并解析 Taskwarrior 数据文件
//!   app/      → 运行时状态管理
//!   ui/       → 所有渲染逻辑

mod data;
mod app;
mod ui;

use std::time::Duration;
use anyhow::Result;
use ratatui::crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use app::{Action, AppState, Keybindings, state::InputMode};
use data::DataStore;

fn main() -> Result<()> {
    // ── 加载 Taskwarrior 数据 ─────────────────────────────────────────────────
    let store = DataStore::load()?;
    let mut state = AppState::new(store);

    // ── 初始化终端原始模式 ────────────────────────────────────────────────────
    // raw mode：禁用行缓冲和回显，让程序直接处理每一个按键事件
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    // 进入备用屏幕（alternate screen），退出时自动恢复原终端内容
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.hide_cursor()?;

    // ── 运行主事件循环 ────────────────────────────────────────────────────────
    let result = run(&mut terminal, &mut state);

    // ── 恢复终端状态（必须在程序退出前执行，否则终端会损坏）────────────────
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
    )?;
    terminal.show_cursor()?;

    result
}

/// 主事件循环。
///
/// 每轮循环：
/// 1. 渲染当前帧
/// 2. 等待最多 16ms 的按键事件（约 60fps）
/// 3. 将按键事件分发给对应的处理逻辑
/// 4. 检查退出标志
fn run(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    state: &mut AppState,
) -> Result<()> {
    // 帮助弹窗的显示状态（局部状态，不放入 AppState）
    let mut show_help = false;

    loop {
        // ── 渲染当前帧 ────────────────────────────────────────────────────────
        terminal.draw(|frame| {
            ui::render(frame, state);
            if show_help {
                ui::help_popup::render(frame);
            }
        })?;

        // ── 等待按键事件（超时 16ms）─────────────────────────────────────────
        if !event::poll(Duration::from_millis(16))? {
            continue;
        }

        let ev = event::read()?;

        // 只处理按键按下事件，忽略按键释放（Windows 下会额外产生释放事件）
        let Event::Key(key) = ev else { continue };
        if key.kind != KeyEventKind::Press { continue }

        // 任意按键都清除上一条状态消息，避免提示长期占用状态栏
        state.status_message = None;

        // ── 输入模式：直接处理原始按键，绕过快捷键映射 ───────────────────────
        // 必须在 Keybindings::map 之前判断，否则 'e'、's' 等字符会被
        // 提前转换为导航 Action，导致输入缓冲区收不到这些字符。
        if state.input_mode != InputMode::Normal {
            handle_input_key(key, state);
            if state.should_quit { break; }
            continue;
        }

        // ── 普通模式：将按键映射为 Action 后分发 ─────────────────────────────
        let Some(action) = Keybindings::map(key) else { continue };

        match action {
            // 退出程序
            Action::Quit => state.quit(),

            // 切换帮助弹窗显示状态
            Action::ShowHelp => show_help = !show_help,

            // Esc：关闭帮助弹窗或取消当前输入
            Action::Cancel => {
                show_help = false;
                state.cancel_input();
            }

            // 向上移动光标（根据当前焦点面板决定移动哪个列表）
            Action::CursorUp => match state.focus {
                app::state::FocusedPanel::ProjectTree => state.project_cursor_up(),
                _ => state.task_cursor_up(),
            },

            // 向下移动光标
            Action::CursorDown => match state.focus {
                app::state::FocusedPanel::ProjectTree => state.project_cursor_down(),
                _ => state.task_cursor_down(),
            },

            // 向上翻页（每次移动 10 行）
            Action::PageUp => {
                for _ in 0..10 {
                    match state.focus {
                        app::state::FocusedPanel::ProjectTree => state.project_cursor_up(),
                        _ => state.task_cursor_up(),
                    }
                }
            }

            // 向下翻页
            Action::PageDown => {
                for _ in 0..10 {
                    match state.focus {
                        app::state::FocusedPanel::ProjectTree => state.project_cursor_down(),
                        _ => state.task_cursor_down(),
                    }
                }
            }

            // 跳转到列表顶部
            Action::GoToTop => match state.focus {
                app::state::FocusedPanel::ProjectTree => {
                    state.project_cursor = 0;
                    state.refresh_visible_tasks();
                }
                _ => state.task_cursor = 0,
            },

            // 跳转到列表底部
            Action::GoToBottom => match state.focus {
                app::state::FocusedPanel::ProjectTree => {
                    state.project_cursor = state.visible_projects.len().saturating_sub(1);
                    state.refresh_visible_tasks();
                }
                _ => {
                    state.task_cursor = state.visible_tasks.len().saturating_sub(1);
                }
            },

            // Tab：焦点顺序切换 ProjectTree → TaskList → TaskDetail → ProjectTree
            Action::CursorRight => {
                state.focus = match state.focus {
                    app::state::FocusedPanel::ProjectTree => app::state::FocusedPanel::TaskList,
                    app::state::FocusedPanel::TaskList    => app::state::FocusedPanel::TaskDetail,
                    app::state::FocusedPanel::TaskDetail  => app::state::FocusedPanel::ProjectTree,
                };
            }

            // Shift+Tab：焦点逆序切换
            Action::CursorLeft => {
                state.focus = match state.focus {
                    app::state::FocusedPanel::ProjectTree => app::state::FocusedPanel::TaskDetail,
                    app::state::FocusedPanel::TaskList    => app::state::FocusedPanel::ProjectTree,
                    app::state::FocusedPanel::TaskDetail  => app::state::FocusedPanel::TaskList,
                };
            }

            // Enter/Space：展开或折叠当前项目节点
            Action::ToggleExpand => state.toggle_project_expand(),

            // 切换是否在任务列表中包含子项目的任务
            Action::ToggleSubprojects => {
                state.include_subprojects = !state.include_subprojects;
                state.refresh_visible_tasks();
            }

            // 进入快速添加任务模式
            Action::AddTask => state.start_add_task(),

            // 将选中任务标记为完成
            Action::MarkDone => {
                if let Some(uuid) = state.selected_task_uuid().map(|s| s.to_string()) {
                    run_task_command(&["done", &uuid], state);
                }
            }

            // 删除选中任务（跳过确认提示）
            Action::DeleteTask => {
                if let Some(uuid) = state.selected_task_uuid().map(|s| s.to_string()) {
                    run_task_command(&["delete", &uuid, "rc.confirmation=off"], state);
                }
            }

            // 切换是否显示已完成的任务
            Action::ToggleCompleted => state.toggle_show_completed(),

            // 从磁盘重新加载数据
            Action::Refresh => state.reload(),

            // 其他 action 在普通模式下忽略
            _ => {}
        }

        if state.should_quit {
            break;
        }
    }

    Ok(())
}

/// 在输入模式下处理原始按键事件。
///
/// 直接匹配 `KeyCode` 而非经过映射的 `Action`，从而避免
/// 'e'、's' 等字符被快捷键系统拦截而无法输入到缓冲区。
///
/// # 参数
/// - `key`：crossterm 原始按键事件
/// - `state`：可变的应用状态引用
fn handle_input_key(key: ratatui::crossterm::event::KeyEvent, state: &mut AppState) {
    match key.code {
        // 确认：提交当前输入缓冲区的内容
        KeyCode::Enter => state.submit_add_task(),
        // 取消：清空缓冲区并退回普通模式
        KeyCode::Esc => state.cancel_input(),
        // 退格：删除缓冲区最后一个字符
        KeyCode::Backspace => state.input_pop(),
        // 所有可打印字符追加到输入缓冲区
        KeyCode::Char(c) => state.input_push(c),
        // 其他按键忽略（方向键等在输入模式下无效）
        _ => {}
    }
}

/// 执行一条 `task` 子命令，成功后自动重新加载数据刷新视图。
///
/// # 参数
/// - `args`：传给 `task` 命令的参数切片，例如 `&["done", "uuid-xxx"]`
/// - `state`：命令执行成功后调用 `reload()` 刷新任务列表
fn run_task_command(args: &[&str], state: &mut AppState) {
    match std::process::Command::new("task").args(args).output() {
        Ok(out) if out.status.success() => {
            // 命令成功，重新加载数据
            state.reload();
        }
        Ok(out) => {
            // 命令执行但返回非零退出码
            let err = String::from_utf8_lossy(&out.stderr);
            state.status_message = Some(format!("task 命令失败：{}", err));
        }
        Err(e) => {
            // 无法启动 task 进程（未安装或不在 PATH 中）
            state.status_message = Some(format!("无法执行 task：{}", e));
        }
    }
}
