//! Task discovery within a desk directory. A task is any immediate
//! subdirectory of the desk that has a `.tec/units` file (same convention
//! tec's own C tooling uses for tasks).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::unit::Unit;

pub struct Task {
    pub id: String,
    pub desc: Option<String>,
    pub stage: Option<String>,
}

pub fn list_tasks(desk: &Path) -> io::Result<Vec<Task>> {
    let mut tasks = Vec::new();

    for entry in fs::read_dir(desk)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        if !path.join(".tec/units").is_file() {
            continue;
        }

        let units = Unit::load(&path.join(".tec/units"));
        let column = Unit::load(&path.join(".tec/column"));

        tasks.push(Task {
            id: entry.file_name().to_string_lossy().into_owned(),
            desc: units.get("desc").map(str::to_string),
            stage: column.get("name").map(str::to_string),
        });
    }

    tasks.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(tasks)
}

pub fn task_dir(desk: &Path, id: &str) -> PathBuf {
    desk.join(id)
}

/// Resolves a task argument: '.' and '..' are read from the desk's
/// `.tec/toggles` file ("curr"/"prev" keys, written by tec's own toggle
/// tracking), anything else is taken as a literal task id.
pub fn resolve_id(desk: &Path, spec: &str) -> Result<String, String> {
    match spec {
        "." => toggle_get(desk, "curr")
            .ok_or_else(|| "no current task ('.'): desk has no .tec/toggles 'curr' entry".to_string()),
        ".." => toggle_get(desk, "prev")
            .ok_or_else(|| "no previous task ('..'): desk has no .tec/toggles 'prev' entry".to_string()),
        _ => Ok(spec.to_string()),
    }
}

fn toggle_get(dir: &Path, key: &str) -> Option<String> {
    let path = dir.join(".tec/toggles");
    if !path.is_file() {
        return None;
    }
    Unit::load(&path).get(key).map(str::to_string)
}

/// Resolves a desk directory from taskbase/env/desk, the same way gmux's
/// `TecArgs` does (see tec/pgn/gmux `TecArgs.get()`): explicit `env`/`desk`
/// names win; otherwise each is read from its parent's `.tec/toggles`
/// "curr" entry (taskbase's toggles name the current env, that env's
/// toggles name the current desk within it). Each resolved level is
/// checked to actually exist on disk before moving to the next.
pub fn resolve_desk(
    taskbase: &Path,
    env: Option<&str>,
    desk: Option<&str>,
) -> Result<PathBuf, String> {
    let env_name = match env {
        Some(e) => e.to_string(),
        None => toggle_get(taskbase, "curr").ok_or_else(|| {
            format!(
                "no current environment in '{}' (missing .tec/toggles 'curr')",
                taskbase.display()
            )
        })?,
    };
    let env_dir = taskbase.join(&env_name);
    if !env_dir.is_dir() {
        return Err(format!("'{}': no such environment", env_name));
    }

    let desk_name = match desk {
        Some(d) => d.to_string(),
        None => toggle_get(&env_dir, "curr").ok_or_else(|| {
            format!(
                "no current desk in '{}' (missing .tec/toggles 'curr')",
                env_dir.display()
            )
        })?,
    };
    let desk_dir = env_dir.join(&desk_name);
    if !desk_dir.is_dir() {
        return Err(format!("'{}': no such desk", desk_name));
    }

    Ok(desk_dir)
}

/// Resolves a task argument and checks that it actually exists in the desk.
pub fn resolve_existing(desk: &Path, spec: &str) -> Result<String, String> {
    let id = resolve_id(desk, spec)?;
    if !task_dir(desk, &id).join(".tec/units").is_file() {
        return Err(format!(
            "no such task '{}' in desk '{}'",
            id,
            desk.display()
        ));
    }
    Ok(id)
}
