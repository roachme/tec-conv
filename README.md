## conv

Workflow engine for project `tec`. It'll support custom workflow, kanban, and
other workflows.

`conv` operates on a *desk*: a directory whose immediate subdirectories are
tasks (any subdirectory with a `.tec/units` file, same convention as `tec`'s
own tooling). Each task's workflow stage is stored in its `.tec/column` file
(`name : <stage>`, `prio : <index>`), a flat `key : val` file in the same
format as `.tec/units`.

`conv` is a `tec` plugin: install it at `<pgndir>/conv/conv` (this repo
already ships `conv` as a symlink to `target/debug/conv` so `tec conv ls`
works once built) and it's callable as `tec conv <command>`, or run
directly as `conv <command>`.

### Commands

```
conv [options] ls      [-s STAGE]      list tasks in a desk, grouped by workflow stage (default)
conv [options] mv      [<task>] <stage> move a task to a workflow stage
conv [options] next    [<task>]        move a task to its next workflow stage
conv [options] columns                  show the stages in the current workflow, in order
```

`ls` prints one aligned row per task, stage first, then task id, then
description, ordered by workflow stage (unassigned first, then each
configured stage in order, then any other/custom stage names found on
disk). Tasks in the last configured stage ("done" in the built-in default)
are hidden unless `-a`/`--all` is given, or `-s`/`--stage` explicitly asks
for that stage:

```
unassigned  00000014  Fix option PATH exists in cd
blog        00000018  Use GNUlib tree data structure
blog        commit    Add commit command plugin gmux
curr        00000015  Add gmux commit command
```

On a terminal, the stage column is bold green and task IDs are bold blue,
mirroring `tec(1)`'s own color convention (`tec/cli/aux/color.c`):
colorized only when stdout is a terminal, plain otherwise (redirected/
piped output, or `NO_COLOR` set - see https://no-color.org).

Its option set mirrors `gmux(1)`, tec's other plugin:

```
-T, --taskbase PATH  tec taskbase directory
-P, --pgnbase PATH   tec plugin directory (accepted, unused)
-e, --env NAME        environment name (else the taskbase's current-env toggle)
-d, --desk NAME        desk name (else the env's current-desk toggle)
--desk-path PATH        desk directory, bypassing -T/-e/-d resolution entirely
-s, --stage NAME        only list tasks in this stage (ls only)
-a, --all               include 'done' tasks (ls only)
```

The desk to operate on is resolved as: `--desk-path` if given; else
`<taskbase>/<env>/<desk>` (via `-T`/`-e`/`-d`, falling back to their
current-env/current-desk toggles, same as `tec(1)` and `gmux(1)` resolve
them); else the current directory. This is what makes `tec conv ls` work
from any directory, and `conv ls` (no options) work when run standalone
from inside a desk.

`<task>`, if omitted, defaults to the desk's current task (same as gmux's
task-ID argument). It may also be given explicitly as a task id, `.` for
the current task, or `..` for the previous task (read from
`DESK/.tec/toggles`).

### Custom workflows

The list of stages (and their order) is configurable. `conv` looks for a
config file at, in order: `$TEC_CONV_CONFIG`, `$XDG_CONFIG_HOME/tec/conv.cfg`
(or `~/.config/tec/conv.cfg`), then `~/.tec/conv.cfg`, falling back to a
built-in default (`blog`, `curr`, `review`, `done`) if none exist. See
[`conv.cfg.example`](conv.cfg.example) for the file format.
