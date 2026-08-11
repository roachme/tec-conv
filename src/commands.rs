use std::path::Path;

use crate::color::{self, Palette};
use crate::task::{self, Task};
use crate::unit::Unit;
use crate::workflow::Workflow;

pub fn columns() -> Result<(), String> {
    let wf = Workflow::load();

    for (i, stage) in wf.stages.iter().enumerate() {
        println!("{}. {}", i + 1, stage);
    }

    match &wf.source {
        Some(path) => println!("\n(from '{}')", path.display()),
        None => println!("\n(built-in default; see conv.cfg.example to customize)"),
    }
    Ok(())
}

const UNASSIGNED: &str = "unassigned";

pub fn ls(desk: &Path, stage_filter: Option<&str>, show_all: bool) -> Result<(), String> {
    let wf = Workflow::load();
    let tasks = task::list_tasks(desk)
        .map_err(|e| format!("cannot read desk '{}': {}", desk.display(), e))?;

    if tasks.is_empty() {
        println!("no tasks found in '{}'", desk.display());
        return Ok(());
    }

    // By convention the last configured stage is "done"; hide it unless
    // -a/--all was given or the user explicitly asked to see that stage.
    let done_stage = wf.stages.last().map(String::as_str);

    // Column display order: unassigned first, then the configured workflow
    // stages in order, then any other/custom stage names found on disk.
    let mut order: Vec<String> = vec![UNASSIGNED.to_string()];
    order.extend(wf.stages.iter().cloned());
    let mut other: Vec<String> = tasks
        .iter()
        .filter_map(|t| t.stage.clone())
        .filter(|s| wf.index_of(s).is_none())
        .collect();
    other.sort();
    other.dedup();
    order.extend(other);

    let show = |name: &str| match stage_filter {
        Some(f) => f.eq_ignore_ascii_case(name),
        None => show_all || Some(name) != done_stage,
    };

    let mut rows: Vec<(&str, &Task)> = Vec::new();
    for stage in &order {
        if !show(stage) {
            continue;
        }
        let mut group: Vec<&Task> = tasks
            .iter()
            .filter(|t| t.stage.as_deref().unwrap_or(UNASSIGNED) == stage.as_str())
            .collect();
        group.sort_by(|a, b| a.id.cmp(&b.id));
        rows.extend(group.into_iter().map(|t| (stage.as_str(), t)));
    }

    if rows.is_empty() {
        match stage_filter {
            Some(f) => println!("no tasks in stage '{}'", f),
            None if !show_all => {
                println!("no tasks found (pass -a to include 'done' tasks)")
            }
            None => {}
        }
        return Ok(());
    }

    let stage_w = rows.iter().map(|(s, _)| s.len()).max().unwrap_or(0);
    let id_w = rows.iter().map(|(_, t)| t.id.len()).max().unwrap_or(0);
    let palette = Palette::detect();

    for (stage, t) in rows {
        let stage_padded = format!("{:sw$}", stage, sw = stage_w);
        let id_padded = format!("{:iw$}", t.id, iw = id_w);
        println!(
            "{}  {}  {}",
            palette.paint(color::BOLD_GREEN, &stage_padded),
            palette.paint(color::BOLD_BLUE, &id_padded),
            t.desc.as_deref().unwrap_or("-"),
        );
    }
    Ok(())
}

/// Writes the task's `.tec/column` file to point at `stage` (which must
/// already be a valid index into `wf.stages`) and returns the task's
/// previous stage, if any.
fn apply_stage(desk: &Path, id: &str, idx: usize, stage: &str) -> Result<Option<String>, String> {
    let column_path = task::task_dir(desk, id).join(".tec/column");
    let mut column = Unit::load(&column_path);
    let old = column.get("name").map(str::to_string);

    column.set("name", stage);
    column.set("prio", &idx.to_string());
    column
        .save(&column_path)
        .map_err(|e| format!("cannot write '{}': {}", column_path.display(), e))?;

    Ok(old)
}

pub fn mv(desk: &Path, task_spec: &str, stage: &str) -> Result<(), String> {
    let wf = Workflow::load();
    let idx = wf.index_of(stage).ok_or_else(|| {
        format!(
            "unknown stage '{}'. valid stages: {}",
            stage,
            wf.stages.join(", ")
        )
    })?;

    let id = task::resolve_existing(desk, task_spec)?;
    let old = apply_stage(desk, &id, idx, stage)?;

    println!("{}: {} -> {}", id, old.as_deref().unwrap_or("-"), stage);
    Ok(())
}

pub fn next(desk: &Path, task_spec: &str) -> Result<(), String> {
    let wf = Workflow::load();
    if wf.stages.is_empty() {
        return Err("workflow has no stages configured".to_string());
    }

    let id = task::resolve_existing(desk, task_spec)?;
    let column_path = task::task_dir(desk, &id).join(".tec/column");
    let current = Unit::load(&column_path).get("name").map(str::to_string);

    let next_idx = match current.as_deref().and_then(|s| wf.index_of(s)) {
        Some(i) => i + 1,
        None => 0,
    };

    if next_idx >= wf.stages.len() {
        return Err(format!(
            "'{}' is already at the final stage '{}'",
            id,
            wf.stages[wf.stages.len() - 1]
        ));
    }

    let stage = &wf.stages[next_idx];
    apply_stage(desk, &id, next_idx, stage)?;

    println!("{}: {} -> {}", id, current.as_deref().unwrap_or("-"), stage);
    Ok(())
}
