mod color;
mod commands;
mod task;
mod unit;
mod workflow;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

/// Invocation name used in usage text ("conv ls", "tec conv ls").
const PROG: &str = "conv";
/// Error-message prefix, matching the "tec-<plugin>: msg" convention used
/// by tec's other plugins (see gmux's `pgname = "tec-gmux"`).
const LOG_PREFIX: &str = "tec-conv";
const DEFAULT_CMD: &str = "ls";

fn usage() -> String {
    format!(
        "usage: {p} [options] [<command>] [args...]\n\
         \n\
         commands:\n\
         \x20 ls      [-s STAGE]      list tasks in a desk, grouped by workflow stage (default)\n\
         \x20 mv      [<task>] <stage> move a task to a workflow stage\n\
         \x20 next    [<task>]        move a task to its next workflow stage\n\
         \x20 columns                  show the stages in the current workflow, in order\n\
         \x20 help                     show this message\n\
         \n\
         options (same as gmux(1), tec's other plugin):\n\
         \x20 -T, --taskbase PATH  tec taskbase directory\n\
         \x20 -P, --pgnbase PATH   tec plugin directory (accepted, unused)\n\
         \x20 -e, --env NAME       environment name (else the taskbase's current-env toggle)\n\
         \x20 -d, --desk NAME      desk name (else the env's current-desk toggle)\n\
         \x20 --desk-path PATH     desk directory, bypassing -T/-e/-d resolution entirely\n\
         \x20 -s, --stage NAME     only list tasks in this stage (ls only)\n\
         \x20 -a, --all            include 'done' tasks (ls only)\n\
         \n\
         the desk to operate on is resolved as: --desk-path if given; else\n\
         <taskbase>/<env>/<desk> (via -T/-e/-d, falling back to their current-env/\n\
         current-desk toggles, same as tec(1) and gmux(1) resolve them); else the\n\
         current directory.\n\
         \n\
         <task>, if omitted, defaults to the desk's current task (same as gmux's\n\
         task-ID argument). It may also be given explicitly as a task id, '.' for\n\
         the current task, or '..' for the previous task (read from\n\
         DESK/.tec/toggles).\n\
         \n\
         workflow stages are read from, in order: $TEC_CONV_CONFIG,\n\
         $XDG_CONFIG_HOME/tec/conv.cfg (or ~/.config/tec/conv.cfg), ~/.tec/conv.cfg,\n\
         falling back to a built-in default if none of those exist. see\n\
         conv.cfg.example for the file format.\n",
        p = PROG
    )
}

#[derive(Default)]
struct GlobalOpts {
    taskbase: Option<PathBuf>,
    env: Option<String>,
    desk_name: Option<String>,
    desk_path: Option<PathBuf>,
    stage_filter: Option<String>,
    show_all: bool,
    positional: Vec<String>,
}

/// Parses argv the way gmux's argparse-based CLI does: options may appear
/// anywhere, in any order, interleaved with positionals (subcommand +
/// task/stage args), which are collected in the order they're seen.
fn parse_args(args: &[String]) -> Result<GlobalOpts, String> {
    let mut opts = GlobalOpts::default();
    let mut it = args.iter();

    while let Some(a) = it.next() {
        let mut next_val = |name: &str| -> Result<String, String> {
            it.next()
                .cloned()
                .ok_or_else(|| format!("option '{}' requires an argument", name))
        };
        match a.as_str() {
            "-T" | "--taskbase" => opts.taskbase = Some(PathBuf::from(next_val(a)?)),
            "-P" | "--pgnbase" => {
                next_val(a)?; // accepted for tec(1)/gmux(1) parity, not used
            }
            "-e" | "--env" => opts.env = Some(next_val(a)?),
            "-d" | "--desk" => opts.desk_name = Some(next_val(a)?),
            "--desk-path" => opts.desk_path = Some(PathBuf::from(next_val(a)?)),
            "-s" | "--stage" => opts.stage_filter = Some(next_val(a)?),
            "-a" | "--all" => opts.show_all = true,
            _ => opts.positional.push(a.clone()),
        }
    }

    Ok(opts)
}

/// Resolves the desk directory to operate on, mirroring gmux's `TecArgs`
/// resolution: an explicit path wins outright; otherwise -T/-e/-d (falling
/// back to their current-env/current-desk toggles) build
/// taskbase/env/desk; with no location info at all, use the current
/// directory (conv's own standalone fallback, gmux has no equivalent since
/// it's always invoked through tec).
fn resolve_desk(opts: &GlobalOpts) -> Result<PathBuf, String> {
    if let Some(p) = &opts.desk_path {
        return Ok(p.clone());
    }

    if opts.taskbase.is_some() || opts.env.is_some() || opts.desk_name.is_some() {
        let taskbase = opts
            .taskbase
            .as_ref()
            .ok_or_else(|| "'-e'/'-d' require '-T' (taskbase)".to_string())?;
        return task::resolve_desk(taskbase, opts.env.as_deref(), opts.desk_name.as_deref());
    }

    env::current_dir().map_err(|e| format!("cannot get current directory: {}", e))
}

fn run(opts: GlobalOpts) -> Result<(), String> {
    let mut positional = opts.positional.iter();
    let cmd = positional.next().map(String::as_str).unwrap_or(DEFAULT_CMD);
    let args: Vec<&str> = positional.map(String::as_str).collect();

    match cmd {
        "help" | "-h" | "--help" => {
            print!("{}", usage());
            Ok(())
        }
        "ls" => {
            if !args.is_empty() {
                return Err("usage: conv [options] ls".to_string());
            }
            let desk = resolve_desk(&opts)?;
            commands::ls(&desk, opts.stage_filter.as_deref(), opts.show_all)
        }
        "mv" => {
            let (task, stage) = match args.as_slice() {
                [stage] => (".", *stage),
                [task, stage] => (*task, *stage),
                _ => return Err("usage: conv [options] mv [<task>] <stage>".to_string()),
            };
            let desk = resolve_desk(&opts)?;
            commands::mv(&desk, task, stage)
        }
        "next" => {
            let task = match args.as_slice() {
                [] => ".",
                [task] => *task,
                _ => return Err("usage: conv [options] next [<task>]".to_string()),
            };
            let desk = resolve_desk(&opts)?;
            commands::next(&desk, task)
        }
        "columns" => {
            if !args.is_empty() {
                return Err("usage: conv [options] columns".to_string());
            }
            commands::columns()
        }
        other => Err(format!("unknown command '{}'\n\n{}", other, usage())),
    }
}

fn main() -> ExitCode {
    let raw_args: Vec<String> = env::args().skip(1).collect();

    if raw_args.is_empty() {
        eprint!("{}", usage());
        return ExitCode::from(2);
    }

    let result = parse_args(&raw_args).and_then(run);

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: {}", LOG_PREFIX, e);
            ExitCode::FAILURE
        }
    }
}
