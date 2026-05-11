# Hyprkool
An opinionated [Hyprland](https://github.com/hyprwm/Hyprland) plugin that tries to replicate the feel of KDE activities and grid layouts.

### Demo Video
Check out our [demo video](https://youtu.be/tim5r6Yo6TA) to see Hyprkool in action:

# Features
- switch desktops when cursor touches screen edges
- grid layout
- info commands for tools like eww and waybar
- an optional daemon for stateful commands
- ~a grid overview~ [overview feature is no longer supported](https://github.com/thrombe/hyprkool/issues/27#issuecomment-2940452377)
- [harpoon](https://github.com/ThePrimeagen/harpoon) but for hyprland workspaces

# Usage
Hyprkool is a single Rust binary (CLI + optional daemon). The C++ plugin is no
longer required — workspace animation switching is now handled entirely from the
daemon by toggling the `animation` keyword via `hyprctl` (using
[hyprland-rs](https://crates.io/crates/hyprland)).

Direction handling: Hyprland decides slide direction from workspace ID order,
not from any direction hint. To make slide directions match the grid, the
daemon **lazily pre-creates all cells of an activity in row-major order the
first time you enter that activity** — so each activity's workspace IDs end up
sequential, and `slide` / `slidevert` flow the right way. Pre-creation is done
silently with workspace animations disabled; the cost is roughly **50–100 ms
per activity, paid once**, and only for activities you actually visit.

Each pre-created cell is also marked `persistent:true` (via Hyprland's
`workspace` keyword rule) so it survives empty+unfocused. This is what makes
the row-major dispatch loop actually preserve IDs — without persistence,
Hyprland would auto-destroy each cell as soon as the next dispatch unfocused it
— and it's also what makes a daemon crash safe: the persistent rules and the
created workspaces live in Hyprland's own memory and outlive the daemon. After
a crash + restart, the daemon's first call into an activity finds every cell
already there with its original sequential IDs, sees nothing missing, and
no-ops.

Wrap-around moves (e.g. moving "left" from column 1 to column N) and
diagonal cursor-edge corners always use `fade`, since ID delta can't represent
a wrap.

The daemon component of Hyprkool is optional but required for certain features, including:
- Desktop switching when the cursor touches screen edges.
- Remembering the last workspace per activity.
- Harpoon for workspaces (named-focus)
- Per-direction workspace slide animations (the keyword override only fires
  while the daemon is running).

# Version Compatibility
The plugin is tested and compatible with the following versions of Hyprland. While the daemon and cli should work with any reasonably new version of Hyprland.

| Hyprland version      | hyprkool version      |
| ------------- | ------------- |
| [v0.39.x](https://github.com/hyprwm/Hyprland/releases/tag/v0.39.1) | [v0.5.x](https://github.com/thrombe/hyprkool/releases/tag/0.5.3) |
| [v0.40.x](https://github.com/hyprwm/Hyprland/releases/tag/v0.40.0) | [v0.6.x](https://github.com/thrombe/hyprkool/releases/tag/0.6.0) |
| [v0.41.0](https://github.com/hyprwm/Hyprland/releases/tag/v0.41.0), [v0.41.1](https://github.com/hyprwm/Hyprland/releases/tag/v0.41.1) | [v0.7.0](https://github.com/thrombe/hyprkool/releases/tag/0.7.0) |
| [v0.41.2](https://github.com/hyprwm/Hyprland/releases/tag/v0.41.2) | [v0.7.1](https://github.com/thrombe/hyprkool/releases/tag/0.7.1) |
| [v0.42.0](https://github.com/hyprwm/Hyprland/releases/tag/v0.42.0), [v0.43.0](https://github.com/hyprwm/Hyprland/releases/tag/v0.43.0), [v0.44.x](https://github.com/hyprwm/Hyprland/releases/tag/v0.44.1) | [v0.7.2](https://github.com/thrombe/hyprkool/releases/tag/0.7.2) |
| [v0.45.x](https://github.com/hyprwm/Hyprland/releases/tag/v0.45.2) | [v0.7.3](https://github.com/thrombe/hyprkool/releases/tag/0.7.3) |
| [v0.46.x](https://github.com/hyprwm/Hyprland/releases/tag/v0.46.2) | [v0.7.4](https://github.com/thrombe/hyprkool/releases/tag/0.7.4) |
| [v0.47.x](https://github.com/hyprwm/Hyprland/releases/tag/v0.47.1) | [v0.7.5](https://github.com/thrombe/hyprkool/releases/tag/0.7.5) |
| [v0.49.0](https://github.com/hyprwm/Hyprland/releases/tag/v0.49.0) | [v0.7.6](https://github.com/thrombe/hyprkool/releases/tag/0.7.6) |
| [v0.50.0](https://github.com/hyprwm/Hyprland/releases/tag/v0.50.0) | [v0.7.7](https://github.com/thrombe/hyprkool/releases/tag/0.7.7) |
| [v0.50.1](https://github.com/hyprwm/Hyprland/releases/tag/v0.50.1) | [v0.8.0](https://github.com/thrombe/hyprkool/releases/tag/0.8.0), [v0.9.1](https://github.com/thrombe/hyprkool/releases/tag/0.9.1) |
| [v0.51.0](https://github.com/hyprwm/Hyprland/releases/tag/v0.51.0) | [v0.9.2](https://github.com/thrombe/hyprkool/releases/tag/0.9.1) |
| [v0.55.0](https://github.com/hyprwm/Hyprland/releases/tag/v0.55.0) | master |

> Note: starting with the rewrite on `hyprland = "0.4.0-beta.3"`, the C++ plugin
> is no longer required. The CLI/daemon talks to Hyprland purely over its IPC
> sockets, so the version pin above only matters for users still loading the
> legacy plugin.

> Note: Hyprland v0.55.0 introduced a Lua-based config manager that breaks
> the old `hyprctl dispatch` and `hyprctl keyword` IPC syntax. hyprkool now
> probes at startup which config manager is active and emits Lua-form
> dispatchers (`hl.dsp.focus({...})`) and Lua-form keywords
> (`hl.animation({...})`, `hl.workspace_rule({...})`) when the Lua config
> is in use, falling back to legacy syntax otherwise.

# Installing Cli/Daemon
<!-- enable when new version of hyprland-rs drops -->
<!-- ### Cargo -->
<!-- ```zsh -->
<!-- cargo install --locked hyprkool -->
<!-- ``` -->

## Install from source
```zsh
git clone https://github.com/thrombe/hyprkool
cd hyprkool
cargo install --locked --path .
```

## Nix
Try it out
```nix
nix run github:thrombe/hyprkool
```

Else add the following to your nix flake
```nix
{
  inputs = {
    # ...
    # define flake input
    hyprkool.url = "github:thrombe/hyprkool";
  };

  # ...

    # then add it to your environment packages
    packages = [
      inputs.hyprkool.packages."${system}".default
    ];

  # ...
}
```

## Installing the Plugin
The C++ plugin is no longer needed for any feature in this rewrite — the daemon
sets the workspace animation style itself by writing the `animation` keyword
through Hyprland's IPC. You can skip this whole section unless you specifically
want the legacy plugin.

### using [hyprpm](https://wiki.hyprland.org/0.39.0/Plugins/Using-Plugins/#hyprpm)
```zsh
hyprpm add https://github.com/thrombe/hyprkool
hyprpm enable hyprkool
```

### Nix
It is recommended that you are using Hyprland flake.
You can install hyprkool plugin just like other [hyprland plugins](https://github.com/hyprwm/hyprland-plugins?tab=readme-ov-file#nix).

#### with hyprland as a flake
```nix
{
  inputs = {
    # ...
    hyprland.url = "github:hyprwm/Hyprland";
    hyprkool = {
      url = "github:thrombe/hyprkool";
      inputs.hyprland.follows = "hyprland";
    };
  };

  # ...

    # then, you can use the plugins with the Home Manager module
    {inputs, pkgs, ...}: {
      wayland.windowManager.hyprland = {
        enable = true;
        # ...
        plugins = [
          inputs.hyprkool.packages.${pkgs.system}.hyprkool-plugin
          # ...
        ];
      };
    }

  # ...
}
```

#### with hyprland from nixpkgs
```nix
{
  inputs = {
    # ...
    hyprkool.url = "github:thrombe/hyprkool";
  };

  # ...

    # then, you can use the plugins with the Home Manager module
    {inputs, pkgs, ...}: {
      wayland.windowManager.hyprland = {
        enable = true;
        # ...
        plugins = [
          inputs.hyprkool.packages.${pkgs.system}.hyprkool-plugin.override {
            hyprland = pkgs.hyprland;
          }
          # ...
        ];
      };
    }

  # ...
}
```

# Example Configs
## Configure hyprkool
~/.config/hypr/hyprkool.toml
```toml
# activity names (first activity is treated as default)
# note: only a-z A-Z 0-9 - _ characters are allowed in the name
activities = ["my-default-activity", "my-activity"]

# number of workspaces in x and y dimensions
workspaces = [2, 2]

# specify some named foci to load by default
named_focii = { "1" = "my-activity:(1 1)", "2" = "my-activity:(2 2)" }

# specify icon theme for `hyprkool info` commands
icon_theme = "Papirus"

# specify the default value of --window-icon-try-min-size for `hyprkool info` commands
window_icon_try_min_size = 32

[daemon]
# remember last focused workspace in an activity
remember_activity_focus = true

# execute fallback commands if daemon cannot be reached
fallback_commands = true

[daemon.mouse]
switch_workspace_on_edge = true

# how often to poll for cursor position
polling_rate = 300 # in ms

# number of pixels to consider as edge
edge_width = 0

# number of pixels to push cursor inside when it loops around
edge_margin = 2

[animations]
# Hyprkool overwrites the workspaces `animation` keyword right before
# every switch. These knobs control the keyword it writes:
#   animation = workspaces, 1, <speed>, <curve>, <style>
# Speed is in deciseconds (Hyprland's unit). 4 = 0.4 s.
speed = 4
curve = "default"
# Per-direction style overrides. Anything Hyprland accepts as a workspaces
# style works, including the percent-suffixed forms (e.g. "slidefade %50").
slide_style = "slide"        # left / right grid moves
slidevert_style = "slidevert" # up / down grid moves
fade_style = "fade"          # activity switches, named-focus, wraps
```

## Hyprland config
~/.config/hypr/hyprland.conf
```conf
animations {
  ...

  # set a baseline workspace animation; the hyprkool daemon will override this
  # at runtime (via `hyprctl keyword animation`) to `slide` / `slidevert` /
  # `fade` depending on the kind of switch (horizontal / vertical / activity).
  animation = workspaces, 1, 2, default, fade
}

# Switch activity
bind = $mainMod, TAB, exec, hyprkool next-activity -c

# Move active window to a different acitvity
bind = $mainMod CTRL, TAB, exec, hyprkool next-activity -c -w

# Switch monitor
bind = $mainMod, code:49, exec, $hyprkool next-monitor -c

# Move active window to a different monitor
bind = $mainMod CTRL, code:49, exec, $hyprkool next-monitor -c -w

# Swap active workspaces on current and next monitor
bind = $mainMod SHIFT, code:49, exec, $hyprkool swap-monitors-active-workspace
bind = $mainMod CTRL SHIFT, code:49, exec, $hyprkool swap-monitors-active-workspace -w

# Relative workspace jumps
bind = $mainMod, h, exec, hyprkool move-left -c
bind = $mainMod, l, exec, hyprkool move-right -c
bind = $mainMod, j, exec, hyprkool move-down -c
bind = $mainMod, k, exec, hyprkool move-up -c

# Move active window to a workspace
bind = $mainMod CTRL, h, exec, hyprkool move-left -c -w
bind = $mainMod CTRL, l, exec, hyprkool move-right -c -w
bind = $mainMod CTRL, j, exec, hyprkool move-down -c -w
bind = $mainMod CTRL, k, exec, hyprkool move-up -c -w

# toggle special workspace
bind = $mainMod, SPACE, exec, hyprkool toggle-special-workspace -n minimized
# move active window to special workspace without switching to that workspace
bind = $mainMod, s, exec, hyprkool toggle-special-workspace -n minimized -w -s

# harpoon for workspaces (previously known as named-focus :P)
# switch to named focus
bind = $mainMod, 1, exec, hyprkool switch-named-focus -n 1
bind = $mainMod, 2, exec, hyprkool switch-named-focus -n 2
bind = $mainMod, 3, exec, hyprkool switch-named-focus -n 3
# set / delete named focus
bind = $mainMod SHIFT, 1, exec, hyprkool set-named-focus -n 1
bind = $mainMod SHIFT, 2, exec, hyprkool set-named-focus -n 2
bind = $mainMod SHIFT, 3, exec, hyprkool set-named-focus -n 3

# this is optional, but it can provide features like
# - remembering the last focused workspace in an activity
# - switch workspaces when mouse touches screen edges
# - named focus
# - directional workspace slide animations
exec-once = hyprkool daemon -m

# the C++ plugin is no longer required for any feature, so this line
# is no longer needed:
# exec-once = hyprpm reload -n
```

## Troubleshooting
#### hyprkool move-xxx does not work
For some of the hyprkool commands to work correctly, you need to switch to a hyprkool activity

#### Hyprkool can't find icons?
If hyprkool can't find icons, you can specify the name of the icon pack for hyprkool to use. for example
```zsh
# assuming the Papirus icons are installed
hyprkool info -m monitors-all-info -t Papirus
```

#### Some command does not work
If a command does not work when using keybinds, try executing the same command in a terminal. Sometimes the error messages
will give you a clue into what could be wrong.
Also try using `--force-no-daemon` flag to check if something is wrong with the running daemon.

#### Hyprkool does not do anything when run using Hyprland keybinds
depending on how you install hyprkool cli, hyprland's `exec` dispatch might have some trouble finding your hyprkool binary.
in such cases, i recommend doing something like this:
first run `which hyprkool` in your terminal and copy the path.
then make the following changes to hyprland.conf
```conf
$hyprkool = "/absolute/path/to/hyprkool"

# then set up any keybinds using this variable
bind = $mainMod, l, exec, $hyprkool move-right
```
## Info commands
Hyprkool supports some additional info commands that help you to build widgets using applications like
[waybar](https://github.com/Alexays/Waybar) and [eww](https://github.com/elkowar/eww).

for example, ```hyprkool info -m monitors-all-info``` prints info about all monitors, workspaces for those monitors and open windows for those workspaces in a hierarchy.

Note: the --monitor or -m flag makes this info print in an infinite loop. this however is very efficient
as it is event based and not polling based.
eww (using [`deflisten`](https://github.com/elkowar/eww/blob/f1ec00a1c9a24c0738fb5d5ac309d6af16e67415/docs/src/configuration.md#adding-dynamic-content))
and waybar (using [`exec`](https://github.com/Alexays/Waybar/wiki/Module:-Custom#continuous-script)) both support
this kind of efficient updates.

### Eww config
Example eww config can be found in [my dotfiles](https://github.com/thrombe/dotfiles-promax/blob/6db936b8db7718cae36e26d57878bc4447bd930e/configma/tools/home/.config/eww/eww.yuck).

# Contributing
Contributions are welcome to Hyprkool! If you're fixing a bug, adding a feature, or making an improvement, feel free to submit a pull request (PR) to help enhance the plugin.

### Guidelines:
- Target the `dev` branch for all contributions. This ensures the `master` branch remains stable while we continue to work on new features and fixes.
- Provide clear reproduction steps when fixing a bug. If you're resolving an issue, include detailed instructions on how to reproduce the bug so the fix can be verified.
- Test your changes. If you're introducing new functionality or addressing a bug, ensure everything works as expected.

If you have any questions or concerns about your contribution, don't hesitate to open an issue or ask for feedback.
