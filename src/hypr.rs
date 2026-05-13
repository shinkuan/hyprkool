//! Thin compatibility layer over Hyprland's IPC. Detects whether Hyprland is
//! running with the Lua config manager (0.55.0+) and emits Lua-form
//! dispatchers when it is; otherwise emits legacy dispatcher strings via
//! `hyprland-rs`. The keyword IPC is unavailable under Lua mode, so the
//! `animation` and `workspace` keywords also get a Lua path here.

use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{anyhow, Context, Result};
use hyprland::dispatch::{Dispatch, DispatchType};
use hyprland::keyword::Keyword;

static USE_LUA: AtomicBool = AtomicBool::new(false);

pub fn use_lua() -> bool {
    USE_LUA.load(Ordering::Relaxed)
}

/// Probe Hyprland once to decide whether we should emit Lua-form dispatchers.
/// Sends `hl.dsp.no_op()`: returns "ok" under a Lua config manager,
/// "Invalid dispatcher" under the legacy hyprlang config manager.
pub async fn init() -> Result<()> {
    let res = Dispatch::call_async(DispatchType::Custom("hl.dsp.no_op()", "")).await;
    USE_LUA.store(res.is_ok(), Ordering::Relaxed);
    Ok(())
}

// hyprland-rs `Custom(name, args)` formats as "{name} {args}" and prefixes it
// with `dispatch `. We pack the entire payload into the first slot so the
// caller controls the whole post-`dispatch ` string.
async fn raw_dispatch(cmd: &str) -> Result<()> {
    let (head, tail) = cmd.split_once(' ').unwrap_or((cmd, ""));
    Dispatch::call_async(DispatchType::Custom(head, tail))
        .await
        .with_context(|| format!("dispatch failed: {}", cmd))
}

fn lua_str(s: &str) -> String {
    let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", escaped)
}

pub async fn focus_workspace_by_name(name: &str, on_current_monitor: bool) -> Result<()> {
    let arg = format!("name:{}", name);
    if use_lua() {
        let lua = format!(
            "hl.dsp.focus({{ workspace = {}, on_current_monitor = {} }})",
            lua_str(&arg),
            on_current_monitor,
        );
        raw_dispatch(&lua).await
    } else {
        let cmd = if on_current_monitor {
            "focusworkspaceoncurrentmonitor"
        } else {
            "workspace"
        };
        raw_dispatch(&format!("{} {}", cmd, arg)).await
    }
}

/// Focus a workspace using a name that already encodes the activity/overview
/// suffix. Distinct from `focus_workspace_by_name` only so callers don't have
/// to thread the (un)prefixed form through.
pub async fn focus_workspace_overview(name: &str) -> Result<()> {
    let arg = format!("name:{}", name);
    if use_lua() {
        let lua = format!(
            "hl.dsp.focus({{ workspace = {} }})",
            lua_str(&arg),
        );
        raw_dispatch(&lua).await
    } else {
        raw_dispatch(&format!("workspace {}", arg)).await
    }
}

pub async fn focus_monitor(name_or_id: &str) -> Result<()> {
    if use_lua() {
        let lua = format!("hl.dsp.focus({{ monitor = {} }})", lua_str(name_or_id));
        raw_dispatch(&lua).await
    } else {
        raw_dispatch(&format!("focusmonitor {}", name_or_id)).await
    }
}

pub async fn focus_window_address(addr: &str) -> Result<()> {
    let arg = format!("address:{}", addr);
    if use_lua() {
        let lua = format!("hl.dsp.focus({{ window = {} }})", lua_str(&arg));
        raw_dispatch(&lua).await
    } else {
        raw_dispatch(&format!("focuswindow {}", arg)).await
    }
}

pub async fn move_cursor(x: i64, y: i64) -> Result<()> {
    if use_lua() {
        let lua = format!("hl.dsp.cursor.move({{ x = {}, y = {} }})", x, y);
        raw_dispatch(&lua).await
    } else {
        raw_dispatch(&format!("movecursor {} {}", x, y)).await
    }
}

pub async fn toggle_special_workspace(name: &str) -> Result<()> {
    if use_lua() {
        let lua = format!("hl.dsp.workspace.toggle_special({})", lua_str(name));
        raw_dispatch(&lua).await
    } else {
        raw_dispatch(&format!("togglespecialworkspace {}", name)).await
    }
}

/// `workspace_ident` must already carry its prefix ("name:foo", "special:foo",
/// "special", a numeric ID, etc.).
pub async fn move_window_to_workspace_silent(workspace_ident: &str) -> Result<()> {
    if use_lua() {
        let lua = format!(
            "hl.dsp.window.move({{ workspace = {}, follow = false }})",
            lua_str(workspace_ident),
        );
        raw_dispatch(&lua).await
    } else {
        raw_dispatch(&format!("movetoworkspacesilent {}", workspace_ident)).await
    }
}

/// Apply an `animation` keyword for the `workspaces` leaf. Under Lua mode the
/// keyword IPC is rejected ("Use eval."), so we smuggle `hl.animation(...)`
/// through dispatch in an immediately-invoked function that returns `no_op()`
/// — the dispatch wrapper requires a dispatcher table.
pub async fn set_workspaces_animation(
    enabled: bool,
    speed: u32,
    curve: &str,
    style: Option<&str>,
) -> Result<()> {
    if use_lua() {
        let style_part = match style {
            Some(s) => format!(", style = {}", lua_str(s)),
            None => String::new(),
        };
        let code = format!(
            "hl.animation({{ leaf = \"workspaces\", enabled = {}, speed = {}, bezier = {}{} }})",
            enabled,
            speed,
            lua_str(curve),
            style_part,
        );
        let lua = format!("(function() {} return hl.dsp.no_op() end)()", code);
        raw_dispatch(&lua).await
    } else {
        let value = match style {
            Some(s) => format!(
                "workspaces, {}, {}, {}, {}",
                if enabled { 1 } else { 0 },
                speed,
                curve,
                s
            ),
            None => format!(
                "workspaces, {}, {}, {}",
                if enabled { 1 } else { 0 },
                speed,
                curve
            ),
        };
        Keyword::set_async("animation", value)
            .await
            .map_err(|e| anyhow!("animation keyword failed: {}", e))?;
        Ok(())
    }
}

/// Add a persistent workspace rule.
pub async fn add_persistent_workspace(name: &str) -> Result<()> {
    if use_lua() {
        let code = format!(
            "hl.workspace_rule({{ workspace = {}, persistent = true }})",
            lua_str(&format!("name:{}", name)),
        );
        let lua = format!("(function() {} return hl.dsp.no_op() end)()", code);
        raw_dispatch(&lua).await
    } else {
        let value = format!("name:{}, persistent:true", name);
        Keyword::set_async("workspace", value)
            .await
            .map_err(|e| anyhow!("workspace keyword failed: {}", e))?;
        Ok(())
    }
}

/// Create (or switch to) a workspace by name. Used during persistent
/// initialization to materialize the grid.
pub async fn create_workspace(name: &str) -> Result<()> {
    let arg = format!("name:{}", name);
    if use_lua() {
        let lua = format!(
            "hl.dsp.focus({{ workspace = {} }})",
            lua_str(&arg),
        );
        raw_dispatch(&lua).await
    } else {
        raw_dispatch(&format!("workspace {}", arg)).await
    }
}
