use std::path::Path;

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

pub fn ls(desk: &Path, stage_filter: Option<&str>) -> Result<(), String> {
    let wf = Workflow::load();
    let tasks = task::list_tasks(desk)
        .map_err(|e| format!("cannot read desk '{}': {}", desk.display(), e))?;

    if tasks.is_empty() {
        println!("no tasks found in '{}'", desk.display());
        return Ok(());
    }

    let mut unassigned: Vec<&Task> = Vec::new();
    let mut staged: Vec<Vec<&Task>> = wf.stages.iter().map(|_| Vec::new()).collect();
    let mut other: Vec<(String, Vec<&Task>)> = Vec::new();

    for t in &tasks {
        match t.stage.as_deref() {
            None => unassigned.push(t),
            Some(s) => match wf.index_of(s) {
                Some(i) => staged[i].push(t),
                None => match other.iter_mut().find(|(name, _)| name == s) {
                    Some(bucket) => bucket.1.push(t),
                    None => other.push((s.to_string(), vec![t])),
                },
            },
        }
    }
    other.sort_by(|a, b| a.0.cmp(&b.0));

    let show = |name: &str| stage_filter.map_or(true, |f| f.eq_ignore_ascii_case(name));
    let mut printed_any = false;

    if !unassigned.is_empty() && show("unassigned") {
        print_bucket("UNASSIGNED", &unassigned);
        printed_any = true;
    }
    for (i, stage) in wf.stages.iter().enumerate() {
        if show(stage) {
            print_bucket(&stage.to_uppercase(), &staged[i]);
            printed_any = true;
        }
    }
    for (name, items) in &other {
        if show(name) {
            print_bucket(name, items);
            printed_any = true;
        }
    }

    if !printed_any {
        if let Some(f) = stage_filter {
            println!("no tasks in stage '{}'", f);
        }
    }
    Ok(())
}

fn print_bucket(name: &str, items: &[&Task]) {
    println!("{} ({})", name, items.len());
    for t in items {
        println!("  {:<10} {}", t.id, t.desc.as_deref().unwrap_or("-"));
    }
    println!();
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
