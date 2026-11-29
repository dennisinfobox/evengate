use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const QUEUE_FILE: &str = "queue.jsonl";

/// One pending task spec. The spec bytes are stored, not a source path, so the
/// queue is self-contained and replayable by inspection. Status is absent by
/// design: once a task exists, its event log is the record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedSpec {
    pub spec: String,
}

pub fn queue_path(tasks_dir: &Path) -> PathBuf {
    tasks_dir.join(QUEUE_FILE)
}

/// Read pending specs in order. A missing file is an empty queue; a malformed
/// line is an error with its line number.
pub fn read(tasks_dir: &Path) -> Result<Vec<QueuedSpec>, String> {
    let path = queue_path(tasks_dir);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let entry = serde_json::from_str(line)
            .map_err(|e| format!("{}:{}: {e}", path.display(), index + 1))?;
        entries.push(entry);
    }
    Ok(entries)
}

/// Append one spec and flush it, so a crash leaves a complete line.
pub fn enqueue(tasks_dir: &Path, spec: &str) -> Result<(), String> {
    fs::create_dir_all(tasks_dir)
        .map_err(|e| format!("cannot create {}: {e}", tasks_dir.display()))?;
    let line = serde_json::to_string(&QueuedSpec {
        spec: spec.to_string(),
    })
    .map_err(|e| format!("cannot encode queue entry: {e}"))?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(queue_path(tasks_dir))
        .map_err(|e| format!("cannot open {}: {e}", queue_path(tasks_dir).display()))?;
    writeln!(file, "{line}").map_err(|e| format!("cannot write the queue: {e}"))?;
    file.sync_data()
        .map_err(|e| format!("cannot flush the queue: {e}"))
}

/// Replace the queue atomically. An empty queue removes the file rather than
/// leaving a zero-line artifact behind.
pub fn write(tasks_dir: &Path, entries: &[QueuedSpec]) -> Result<(), String> {
    let path = queue_path(tasks_dir);
    if entries.is_empty() {
        return match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
        };
    }
    fs::create_dir_all(tasks_dir)
        .map_err(|e| format!("cannot create {}: {e}", tasks_dir.display()))?;
    let mut text = String::new();
    for entry in entries {
        let line =
            serde_json::to_string(entry).map_err(|e| format!("cannot encode queue entry: {e}"))?;
        text.push_str(&line);
        text.push('\n');
    }
    let temp = tasks_dir.join(format!("{QUEUE_FILE}.tmp"));
    fs::write(&temp, text).map_err(|e| format!("cannot write {}: {e}", temp.display()))?;
    fs::rename(&temp, &path).map_err(|e| format!("cannot replace {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_tasks(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("evengate-queue-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn enqueue_and_read_preserve_order() {
        let tasks = temp_tasks("order");
        enqueue(&tasks, "first").unwrap();
        enqueue(&tasks, "second").unwrap();
        let entries = read(&tasks).unwrap();
        assert_eq!(
            entries,
            vec![
                QueuedSpec {
                    spec: "first".into()
                },
                QueuedSpec {
                    spec: "second".into()
                }
            ]
        );
        fs::remove_dir_all(&tasks).unwrap();
    }

    #[test]
    fn writing_the_remaining_entries_keeps_them_and_an_empty_queue_removes_the_file() {
        let tasks = temp_tasks("rewrite");
        enqueue(&tasks, "first").unwrap();
        enqueue(&tasks, "second").unwrap();
        let entries = read(&tasks).unwrap();
        write(&tasks, &entries[1..]).unwrap();
        assert_eq!(read(&tasks).unwrap().len(), 1);
        assert_eq!(read(&tasks).unwrap()[0].spec, "second");

        write(&tasks, &[]).unwrap();
        assert!(!queue_path(&tasks).exists());
        assert!(read(&tasks).unwrap().is_empty());
        fs::remove_dir_all(&tasks).unwrap();
    }

    #[test]
    fn a_malformed_line_reports_its_number() {
        let tasks = temp_tasks("malformed");
        fs::create_dir_all(&tasks).unwrap();
        fs::write(queue_path(&tasks), "{\"spec\":\"ok\"}\nnot json\n").unwrap();
        let error = read(&tasks).unwrap_err();
        assert!(error.contains(":2:"));
        fs::remove_dir_all(&tasks).unwrap();
    }
}
