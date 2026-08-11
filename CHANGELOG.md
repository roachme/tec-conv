## [Unreleased]

### Added

- `conv`: Add workflow-manager commands `ls`, `mv`, and `next` for tasks in a desk (`ls` prints one row per task: stage, task id, description)
- `conv`: Add `.tec/column` as the flat `key : val` file storing a task's workflow stage, alongside the existing `.tec/units`
- `conv`: Add custom workflow config file (`conv.cfg`), searched at `$TEC_CONV_CONFIG`, `$XDG_CONFIG_HOME/tec/conv.cfg` (or `~/.config/tec/conv.cfg`), then `~/.tec/conv.cfg`, falling back to a built-in default
- `conv`: Add `.`/`..` task shorthand for the desk's current/previous task, read from `DESK/.tec/toggles`
- `conv`: Add plugin option set matching `gmux`'s (`-T/--taskbase`, `-P/--pgnbase`, `-e/--env`, `-d/--desk`), so `conv` is callable as `tec conv <command>`
- `conv`: Add `--desk-path` for standalone use outside of tec's env/desk resolution
- `conv`: Default `<task>` arguments to the desk's current task, and the bare command to `ls`, matching gmux's conventions
- `conv`: Add `desc` and `conv.cfg.example` for the plugin directory
- `conv`: Add new command `columns` to show the stages in the current workflow, in order
- `conv`: Colorize `ls` output (bold green stage, bold blue task id) when stdout is a terminal, honoring `NO_COLOR`
- `conv`: Add `-a`/`--all` flag to `ls` to include `done` tasks

### Changed

- `conv`: `ls` no longer shows tasks in the `done` stage by default; pass `-a`/`--all` to include them (an explicit `-s`/`--stage` filter still shows that stage regardless)

### Fixed

### Deleted
