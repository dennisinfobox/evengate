mod event;
mod executor;
mod forge;
mod gate;
mod knowledge;
mod llm;
mod log;
mod machine;
mod queue;
mod sandbox;
mod spec;
mod state;
mod target;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::event::{Event, GateResult};
use crate::executor::ExecCtx;
use crate::machine::Command;
use crate::state::{Phase, RepeatedLesson, State};

const USAGE: &str = "\
ev — Evengate control plane

Usage:
  ev queue <spec.md>                        append a spec to tasks/queue.jsonl
  ev next                                   create and run the first queued task
  ev list                                   list queued specs and task phases
  ev new <spec.md>                          write tasks/<slug>/spec.md and run it
  ev run <spec.md>                          start or resume a task
  ev replay <task-dir>                      rebuild state.json from events.jsonl
  ev materialize <task-dir>                 rebuild project/ and lessons from events.jsonl
  ev approve <task-dir> --reviewer <name> [--reason <text>]
                                            record human approval, then finalize;
                                            --reason is required when the task's
                                            gate set differs from the binary's
  ev reject <task-dir> --reviewer <name> --reason <text>
  ev revise <task-dir> --reviewer <name> [--reason <text>]
                                            re-run the executor with the gate failures
  ev promote <task-dir> --reviewer <name> [--lesson <text>]
                                            add a repeated lesson to rules/
  ev dismiss <task-dir> --reviewer <name> [--lesson <text>]
                                            decline promoting a repeated lesson
  ev abandon <task-dir> --reviewer <name> --reason <text>
  ev help
";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(error) = dispatch(&args) {
        eprintln!("ev: {error}");
        std::process::exit(1);
    }
}

fn dispatch(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("queue") => queue_task(args),
        Some("next") => next_task(args),
        Some("list") => list(args),
        Some("new") => new_task(args),
        Some("run") => run_task(args),
        Some("replay") => replay(args),
        Some("materialize") => materialize(args),
        Some("approve") => decide(args, true),
        Some("reject") => decide(args, false),
        Some("revise") => revise(args),
        Some("promote") => promotion_decision(args, true),
        Some("dismiss") => promotion_decision(args, false),
        Some("abandon") => abandon(args),
        Some("help" | "--help" | "-h") | None => {
            print!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command `{other}`\n\n{USAGE}")),
    }
}

fn queue_task(args: &[String]) -> Result<(), String> {
    let spec_path = PathBuf::from(args.get(1).ok_or("usage: ev queue <spec.md>")?);
    let markdown = fs::read_to_string(&spec_path)
        .map_err(|e| format!("cannot read {}: {e}", spec_path.display()))?;
    let spec = spec::parse(&markdown)?;
    let id = spec::slug(&spec.title);
    let root = executor::repository_root(Path::new("."))?;
    enqueue_spec(&root.join("tasks"), &id, &markdown)?;
    println!("ev: queued `{id}`");
    Ok(())
}

/// Append a spec unless its task already has a log or is already pending. The
/// title slug is the identity, so two different specs cannot share a queue
/// position and then collide at `ev next`.
fn enqueue_spec(tasks_dir: &Path, id: &str, markdown: &str) -> Result<(), String> {
    let task_dir = tasks_dir.join(id);
    let events = log::read_events(&task_dir)
        .map_err(|e| format!("cannot read {}: {e}", log::events_path(&task_dir).display()))?;
    if !events.is_empty() {
        return Err(format!(
            "task `{id}` already exists; queue a spec with another title"
        ));
    }
    for entry in queue::read(tasks_dir)? {
        let queued = spec::parse(&entry.spec)?;
        if spec::slug(&queued.title) == id {
            return Err(format!("task `{id}` is already queued"));
        }
    }
    queue::enqueue(tasks_dir, markdown)
}

fn next_task(_args: &[String]) -> Result<(), String> {
    let root = executor::repository_root(Path::new("."))?;
    let tasks = root.join("tasks");
    let Some((id, task_dir)) = take_next(&tasks)? else {
        println!("ev: queue is empty");
        return Ok(());
    };
    let spec_path = task_dir.join("spec.md");
    println!("ev: task `{id}` at {}", spec_path.display());
    run_spec(&spec_path)
}

/// Take the first pending spec. The entry is removed only after the task
/// directory holds its spec, so a failed creation leaves the queue intact and a
/// crash between the two steps can be retried idempotently.
fn take_next(tasks_dir: &Path) -> Result<Option<(String, PathBuf)>, String> {
    let entries = queue::read(tasks_dir)?;
    let Some(first) = entries.first() else {
        return Ok(None);
    };
    let spec = spec::parse(&first.spec)?;
    let id = spec::slug(&spec.title);
    let task_dir = create_task(tasks_dir, &id, &first.spec)?;
    queue::write(tasks_dir, &entries[1..])?;
    Ok(Some((id, task_dir)))
}

/// A read-only view: queued titles in order and each task directory's folded
/// phase. `unstarted` marks a directory that holds a spec but no events.
#[derive(Debug, Default, PartialEq, Eq)]
struct Listing {
    queued: Vec<(String, Option<String>)>,
    tasks: Vec<(String, String)>,
}

fn list(args: &[String]) -> Result<(), String> {
    if args.len() > 1 {
        return Err("usage: ev list".into());
    }
    let root = executor::repository_root(Path::new("."))?;
    let listing = collect_listing(&root.join("tasks"))?;
    if listing.queued.is_empty() {
        println!("ev: queue is empty");
    } else {
        println!("ev: queue ({} pending)", listing.queued.len());
        for (index, (title, template)) in listing.queued.iter().enumerate() {
            match template {
                Some(template) => {
                    println!("ev:   {}. {title} [template: {template}]", index + 1)
                }
                None => println!("ev:   {}. {title}", index + 1),
            }
        }
    }
    if listing.tasks.is_empty() {
        println!("ev: no tasks");
    } else {
        println!("ev: tasks ({})", listing.tasks.len());
        let width = listing
            .tasks
            .iter()
            .map(|(id, _)| id.len())
            .max()
            .unwrap_or_default();
        for (id, phase) in &listing.tasks {
            println!("ev:   {id:<width$}  {phase}");
        }
    }
    Ok(())
}

fn collect_listing(tasks_dir: &Path) -> Result<Listing, String> {
    let mut queued = Vec::new();
    for entry in queue::read(tasks_dir)? {
        let spec = spec::parse(&entry.spec)?;
        queued.push((spec.title, spec.template));
    }

    let entries = match fs::read_dir(tasks_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Listing {
                queued,
                tasks: Vec::new(),
            })
        }
        Err(error) => return Err(format!("cannot read {}: {error}", tasks_dir.display())),
    };
    let mut tasks = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", tasks_dir.display()))?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let events = log::read_events(&path)
            .map_err(|e| format!("cannot read {}: {e}", log::events_path(&path).display()))?;
        let phase = if events.is_empty() {
            if !path.join("spec.md").is_file() {
                continue;
            }
            "unstarted".to_string()
        } else {
            phase_name(fold(&events).phase)
        };
        tasks.push((entry.file_name().to_string_lossy().into_owned(), phase));
    }
    tasks.sort();
    Ok(Listing { queued, tasks })
}

fn new_task(args: &[String]) -> Result<(), String> {
    let spec_path = PathBuf::from(args.get(1).ok_or("usage: ev new <spec.md>")?);
    let markdown = fs::read_to_string(&spec_path)
        .map_err(|e| format!("cannot read {}: {e}", spec_path.display()))?;
    let spec = spec::parse(&markdown)?;
    let id = spec::slug(&spec.title);
    let root = executor::repository_root(Path::new("."))?;
    let task_dir = create_task(&root.join("tasks"), &id, &markdown)?;
    println!("ev: task `{id}` at {}", task_dir.join("spec.md").display());
    run_spec(&task_dir.join("spec.md"))
}

/// Write `spec.md` into `tasks/<id>/`. A task directory is immutable once an
/// event log exists, so a slug collision or a different existing spec is an
/// error rather than an overwrite.
fn create_task(tasks_dir: &Path, id: &str, markdown: &str) -> Result<PathBuf, String> {
    let task_dir = tasks_dir.join(id);
    let destination = task_dir.join("spec.md");
    let events = log::read_events(&task_dir)
        .map_err(|e| format!("cannot read {}: {e}", log::events_path(&task_dir).display()))?;
    if !events.is_empty() {
        return Err(format!(
            "task `{id}` already exists at {}; use `ev run {}` to resume it or choose another title",
            task_dir.display(),
            destination.display()
        ));
    }
    if destination.exists() {
        let existing = fs::read_to_string(&destination)
            .map_err(|e| format!("cannot read {}: {e}", destination.display()))?;
        if existing != markdown {
            return Err(format!(
                "{} already holds a different spec; choose another title",
                destination.display()
            ));
        }
        return Ok(task_dir);
    }
    fs::create_dir_all(&task_dir)
        .map_err(|e| format!("cannot create {}: {e}", task_dir.display()))?;
    fs::write(&destination, markdown)
        .map_err(|e| format!("cannot write {}: {e}", destination.display()))?;
    Ok(task_dir)
}

fn run_task(args: &[String]) -> Result<(), String> {
    let spec_path = PathBuf::from(args.get(1).ok_or("usage: ev run <spec.md>")?);
    run_spec(&spec_path)
}

fn run_spec(spec_path: &Path) -> Result<(), String> {
    let markdown = fs::read_to_string(spec_path)
        .map_err(|e| format!("cannot read {}: {e}", spec_path.display()))?;
    let spec = spec::parse(&markdown)?;
    let task_dir = spec_path
        .parent()
        .ok_or("spec path has no parent directory")?
        .to_path_buf();

    let mut events = log::read_events(&task_dir)
        .map_err(|e| format!("cannot read {}: {e}", log::events_path(&task_dir).display()))?;
    if events.is_empty() {
        executor::validate_template(&task_dir, &spec)?;
        let base = if spec.is_self_edit() {
            Some(executor::self_edit_base(&task_dir, &spec)?)
        } else {
            None
        };
        let created = Event::TaskCreated {
            spec,
            gates: gate::MANDATORY_V0.to_vec(),
        };
        log::append_event(&task_dir, &created).map_err(|e| format!("cannot append event: {e}"))?;
        events.push(created);
        if let Some(files) = base {
            let base = Event::SelfEditBase { files };
            log::append_event(&task_dir, &base).map_err(|e| format!("cannot append event: {e}"))?;
            events.push(base);
        }
    }
    let state = fold(&events);
    log::write_state(&task_dir, &state).map_err(|e| format!("cannot write state: {e}"))?;
    resume(&task_dir, state)
}

fn resume(task_dir: &Path, mut state: State) -> Result<(), String> {
    let ctx = ExecCtx::new(task_dir, &state.spec)?;
    while let Some(command) = machine::next_command(&state) {
        if command.is_awaiting() {
            match &command {
                Command::RequestHumanReview { artifact } => {
                    if artifact.kind == "promotion" {
                        println!("ev: promotion review required");
                    } else {
                        println!("ev: gate blocked; human review required");
                    }
                    print_blockers(&state);
                }
                _ => println!("ev: waiting for a human decision"),
            }
            break;
        }
        let events = executor::run(&command, &ctx)?;
        if events.is_empty() {
            return Err(format!("executor produced no events for {command:?}"));
        }
        for event in &events {
            log::append_event(task_dir, event).map_err(|e| format!("cannot append event: {e}"))?;
            state = state::reduce(state, event);
            log::write_state(task_dir, &state).map_err(|e| format!("cannot write state: {e}"))?;
        }
        println!(
            "ev: {} -> phase {}",
            command_kind(&command),
            phase_name(state.phase)
        );
    }
    println!("ev: phase {}", phase_name(state.phase));
    if let Some(url) = &state.pr_url {
        println!("ev: pull request {url}");
    }
    if !state.anomalies.is_empty() {
        println!("ev: {} anomaly(ies) recorded", state.anomalies.len());
    }
    Ok(())
}

fn replay(args: &[String]) -> Result<(), String> {
    let task_dir = PathBuf::from(args.get(1).ok_or("usage: ev replay <task-dir>")?);
    let events = log::read_events(&task_dir)
        .map_err(|e| format!("cannot read {}: {e}", log::events_path(&task_dir).display()))?;
    if events.is_empty() {
        return Err(format!("no events to replay in {}", task_dir.display()));
    }
    let state = fold(&events);
    let snapshot = task_dir.join(log::STATE_FILE);
    let previous = fs::read(&snapshot).ok();
    log::write_state(&task_dir, &state).map_err(|e| format!("cannot write state: {e}"))?;
    let current = fs::read(&snapshot).map_err(|e| format!("cannot read state: {e}"))?;
    match previous {
        Some(old) if old == current => println!(
            "ev: replay of {} event(s) produced a byte-identical state.json",
            events.len()
        ),
        Some(_) => {
            return Err("replay produced a state.json that differs from the live snapshot".into())
        }
        None => println!("ev: replay created state.json (no previous snapshot)"),
    }
    Ok(())
}

fn materialize(args: &[String]) -> Result<(), String> {
    let task_dir = PathBuf::from(args.get(1).ok_or("usage: ev materialize <task-dir>")?);
    let report = executor::materialize(&task_dir, &executor::lessons_root())?;
    println!(
        "ev: materialized {} executor response(s) into {} file(s){}",
        report.responses,
        report.files,
        if report.lesson {
            "; rebuilt the lesson file"
        } else {
            ""
        }
    );
    Ok(())
}

/// A task paused before its PR because repeated lessons still need a decision.
/// Used by `approve`, `reject`, and `revise` so the error names the actual
/// pending lessons instead of only reporting the phase.
fn promotion_pause_message(state: &State) -> Option<String> {
    if state.phase != Phase::Verifying || !state::all_mandatory_passed(state) {
        return None;
    }
    let pending = machine::pending_promotions(state);
    if pending.is_empty() {
        return None;
    }
    let mut message = String::from(
        "task is paused for a promotion decision; decide each pending lesson with `ev promote` or `ev dismiss`:\n",
    );
    for (_, repeated) in pending {
        message.push_str(&format!(
            "  - \"{}\" (repeated {} times)\n",
            repeated.text, repeated.count
        ));
    }
    Some(message)
}

/// A hosted pull request must be merged on the host before approval; the
/// host's merge commit becomes the recorded merge. Offline (bare remote)
/// tasks keep the project HEAD behavior.
fn verified_merge(state: &State) -> Result<Option<String>, String> {
    let Some(url) = &state.pr_url else {
        return Ok(None);
    };
    if url.starts_with("file://") {
        return Ok(None);
    }
    let project = spec::slug(&state.spec.title);
    let host = forge::config(&project)?.ok_or_else(|| {
        format!(
            "pull request {url} is hosted; set EVENGATE_GIT_REMOTE and EVENGATE_GIT_TOKEN \
             so ev approve can verify the merge"
        )
    })?;
    match forge::merged_commit(&host, url)? {
        Some(commit) => Ok(Some(commit)),
        None => Err(format!(
            "pull request {url} is not merged; merge it on the host and run ev approve again"
        )),
    }
}

fn decide(args: &[String], approve: bool) -> Result<(), String> {
    let usage = if approve {
        "usage: ev approve <task-dir> --reviewer <name> [--reason <text>]"
    } else {
        "usage: ev reject <task-dir> --reviewer <name> --reason <text>"
    };
    let task_dir = PathBuf::from(args.get(1).ok_or(usage)?);
    let reviewer = flag(args, "--reviewer").ok_or(usage)?.to_string();
    let reason = flag(args, "--reason")
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string);
    let mut events = log::read_events(&task_dir)
        .map_err(|e| format!("cannot read {}: {e}", log::events_path(&task_dir).display()))?;
    if events.is_empty() {
        return Err(format!("no events in {}", task_dir.display()));
    }
    let mut state = fold(&events);
    if let Some(message) = promotion_pause_message(&state) {
        return Err(message);
    }
    if state.phase != Phase::Reviewing {
        return Err(format!(
            "task is in phase {}, not awaiting review",
            phase_name(state.phase)
        ));
    }
    let override_required = approve && machine::gate_set_differs(&state);
    if override_required && reason.is_none() {
        return Err(format!(
            "the task was judged by a different gate set; pass --reason to override \
             (task: {:?}, binary: {:?})",
            state.gate_set(),
            gate::MANDATORY_V0
        ));
    }
    if state.human_decision.is_some() {
        let can_reapprove = override_required
            && matches!(
                &state.human_decision,
                Some(state::HumanDecision::Approved { reason: None, .. })
            );
        if !can_reapprove {
            return Err("a human decision is already recorded".into());
        }
    }
    let event = if approve {
        let merge_commit = verified_merge(&state)?;
        Event::HumanApproved {
            reviewer,
            reason,
            merge_commit,
        }
    } else {
        let reason = reason.ok_or(usage)?;
        Event::HumanRejected { reviewer, reason }
    };
    log::append_event(&task_dir, &event).map_err(|e| format!("cannot append event: {e}"))?;
    state = state::reduce(state, &event);
    log::write_state(&task_dir, &state).map_err(|e| format!("cannot write state: {e}"))?;
    events.push(event);
    resume(&task_dir, fold(&events))
}

fn revise(args: &[String]) -> Result<(), String> {
    let usage = "usage: ev revise <task-dir> --reviewer <name> [--reason <text>]";
    let task_dir = PathBuf::from(args.get(1).ok_or(usage)?);
    let reviewer = flag(args, "--reviewer").ok_or(usage)?.to_string();
    let guidance = flag(args, "--reason").map(str::to_string);
    let mut events = log::read_events(&task_dir)
        .map_err(|e| format!("cannot read {}: {e}", log::events_path(&task_dir).display()))?;
    if events.is_empty() {
        return Err(format!("no events in {}", task_dir.display()));
    }
    let state = fold(&events);
    if let Some(message) = promotion_pause_message(&state) {
        return Err(message);
    }
    let blocked = state.phase == Phase::Verifying
        && matches!(
            machine::next_command(&state),
            Some(Command::RequestHumanReview { .. })
        );
    if !blocked {
        return Err(format!(
            "task is in phase {} and is not blocked by a gate",
            phase_name(state.phase)
        ));
    }
    if state.revisions >= machine::MAX_REVISIONS {
        return Err(format!(
            "revision limit reached ({}); abandon the task or accept the result",
            machine::MAX_REVISIONS
        ));
    }
    let event = Event::RevisionRequested { reviewer, guidance };
    log::append_event(&task_dir, &event).map_err(|e| format!("cannot append event: {e}"))?;
    events.push(event);
    let state = fold(&events);
    log::write_state(&task_dir, &state).map_err(|e| format!("cannot write state: {e}"))?;
    println!(
        "ev: revision {} of {} requested",
        state.revisions,
        machine::MAX_REVISIONS
    );
    resume(&task_dir, state)
}

fn promotion_decision(args: &[String], promote: bool) -> Result<(), String> {
    let command = if promote { "promote" } else { "dismiss" };
    let usage = format!("usage: ev {command} <task-dir> --reviewer <name> [--lesson <text>]");
    let task_dir = PathBuf::from(args.get(1).ok_or(usage.clone())?);
    let reviewer = flag(args, "--reviewer").ok_or(usage)?.to_string();
    let mut events = log::read_events(&task_dir)
        .map_err(|e| format!("cannot read {}: {e}", log::events_path(&task_dir).display()))?;
    if events.is_empty() {
        return Err(format!("no events in {}", task_dir.display()));
    }
    let state = fold(&events);
    if state.phase != Phase::Verifying {
        return Err(format!(
            "task is in phase {}, not verifying",
            phase_name(state.phase)
        ));
    }
    if !state::all_mandatory_passed(&state) {
        return Err("promotion is offered only after every gate passes".into());
    }
    let pending = machine::pending_promotions(&state);
    if pending.is_empty() {
        return Err("no lesson is pending promotion".into());
    }
    let index = match flag(args, "--lesson") {
        Some(text) => {
            let key = knowledge::canonical_lesson(text);
            pending
                .iter()
                .position(|(pending_key, _)| pending_key == &key)
                .or_else(|| {
                    pending
                        .iter()
                        .position(|(pending_key, _)| knowledge::lessons_match(pending_key, &key))
                })
                .ok_or_else(|| {
                    format!(
                        "`{text}` is not a pending lesson; pending: {}",
                        pending_texts(&pending)
                    )
                })?
        }
        None if pending.len() == 1 => 0,
        None => {
            return Err(format!(
                "several lessons are pending; pass --lesson <text>: {}",
                pending_texts(&pending)
            ))
        }
    };
    let (lesson, repeated) = &pending[index];
    if promote {
        let path = knowledge::append_rule(
            &executor::rules_root(),
            &spec::slug(&state.spec.title),
            &repeated.text,
        )?;
        println!("ev: promoted to {}", path.display());
    } else {
        let path = knowledge::append_dismissal(&executor::rules_root(), &repeated.text)?;
        println!("ev: dismissed in {}", path.display());
    }
    let event = if promote {
        Event::LessonPromoted {
            reviewer,
            lesson: lesson.clone(),
        }
    } else {
        Event::LessonDismissed {
            reviewer,
            lesson: lesson.clone(),
        }
    };
    log::append_event(&task_dir, &event).map_err(|e| format!("cannot append event: {e}"))?;
    events.push(event);
    let state = fold(&events);
    log::write_state(&task_dir, &state).map_err(|e| format!("cannot write state: {e}"))?;
    resume(&task_dir, state)
}

fn pending_texts(pending: &[(String, RepeatedLesson)]) -> String {
    pending
        .iter()
        .map(|(_, repeated)| format!("\"{}\"", repeated.text))
        .collect::<Vec<_>>()
        .join("; ")
}

fn abandon(args: &[String]) -> Result<(), String> {
    let usage = "usage: ev abandon <task-dir> --reviewer <name> --reason <text>";
    let task_dir = PathBuf::from(args.get(1).ok_or(usage)?);
    let reviewer = flag(args, "--reviewer").ok_or(usage)?.to_string();
    let reason = flag(args, "--reason").ok_or(usage)?.to_string();
    let mut events = log::read_events(&task_dir)
        .map_err(|e| format!("cannot read {}: {e}", log::events_path(&task_dir).display()))?;
    if events.is_empty() {
        return Err(format!("no events in {}", task_dir.display()));
    }
    let state = fold(&events);
    if matches!(state.phase, Phase::Merged | Phase::Abandoned) {
        return Err(format!("task is already {}", phase_name(state.phase)));
    }
    let event = Event::HumanAbandoned { reviewer, reason };
    log::append_event(&task_dir, &event).map_err(|e| format!("cannot append event: {e}"))?;
    events.push(event);
    let state = fold(&events);
    log::write_state(&task_dir, &state).map_err(|e| format!("cannot write state: {e}"))?;
    resume(&task_dir, state)
}

fn print_blockers(state: &State) {
    let results = if state.phase == Phase::Revising {
        &state.revision_failures
    } else {
        &state.gate_results
    };
    for (id, result) in results {
        match result {
            GateResult::Fail { reason } => println!("ev:   {}: {reason}", gate::label(*id)),
            GateResult::NeedsHuman { question } => {
                println!("ev:   {}: {question}", gate::label(*id))
            }
            GateResult::Pass => {}
        }
    }
    if state::all_mandatory_passed(state) {
        let pending = machine::pending_promotions(state);
        if !pending.is_empty() {
            for (_, repeated) in &pending {
                println!(
                    "ev:   promotion: lesson repeated {} times: \"{}\"",
                    repeated.count, repeated.text
                );
            }
            println!("ev:   use `ev promote` or `ev dismiss` to decide");
        }
    }
    if state.revisions >= machine::MAX_REVISIONS && !state::all_mandatory_passed(state) {
        println!(
            "ev:   revision limit reached ({}); use `ev abandon` to stop",
            machine::MAX_REVISIONS
        );
    }
    if state.phase == Phase::Reviewing && machine::gate_set_differs(state) {
        println!("ev:   gate set changed; approve again with --reason to override");
    }
}

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let index = args.iter().position(|arg| arg == name)?;
    args.get(index + 1).map(String::as_str)
}

fn fold(events: &[Event]) -> State {
    events.iter().fold(state::initial(), state::reduce)
}

fn phase_name(phase: Phase) -> String {
    format!("{phase:?}").to_ascii_lowercase()
}

fn command_kind(command: &Command) -> &'static str {
    match command {
        Command::InvokeAgent { .. } => "invoke-agent",
        Command::RunGate { .. } => "run-gate",
        Command::RequestHumanReview { .. } => "request-human-review",
        Command::OpenPullRequest { .. } => "open-pull-request",
        Command::AwaitHuman => "await-human",
        Command::Finalize { .. } => "finalize",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::Spec;

    fn temp_root(tag: &str) -> PathBuf {
        let root = env::temp_dir().join(format!("evengate-new-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn offline_pull_requests_keep_the_project_head_merge() {
        let state = State {
            pr_url: Some("file:///tmp/remote.git#ev/demo".into()),
            ..State::default()
        };
        assert_eq!(verified_merge(&state).unwrap(), None);
    }

    const SPEC: &str = "# Demo\n\n## Goal\nDo the thing.\n\n## Acceptance\n- it works\n";

    #[test]
    fn promotion_pause_names_the_pending_lessons() {
        let mut state = State {
            phase: Phase::Verifying,
            task_created: true,
            ..State::default()
        };
        for gate in crate::gate::MANDATORY_V0 {
            state.gate_results.insert(gate, GateResult::Pass);
        }
        state.repeated_lessons.insert(
            "keep it small.".into(),
            RepeatedLesson {
                text: "Keep it small.".into(),
                count: 3,
            },
        );

        let message = promotion_pause_message(&state).unwrap();
        assert!(message.contains("Keep it small."), "{message}");
        assert!(message.contains("repeated 3 times"), "{message}");
        assert!(message.contains("ev dismiss"), "{message}");

        state.promotion_decisions.insert(
            "keep it small.".into(),
            crate::state::PromotionDecision::Dismissed,
        );
        assert!(promotion_pause_message(&state).is_none());
    }

    #[test]
    fn create_task_writes_the_spec_under_the_title_slug() {
        let root = temp_root("write");
        let tasks = root.join("tasks");
        let task = create_task(&tasks, "demo", SPEC).unwrap();
        assert_eq!(task, tasks.join("demo"));
        assert_eq!(fs::read_to_string(task.join("spec.md")).unwrap(), SPEC);

        // Re-running with the same spec is idempotent.
        assert_eq!(create_task(&tasks, "demo", SPEC).unwrap(), task);

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn create_task_refuses_a_different_spec_or_an_existing_log() {
        let root = temp_root("conflict");
        let tasks = root.join("tasks");
        create_task(&tasks, "demo", SPEC).unwrap();

        let error = create_task(&tasks, "demo", "# Other\n").unwrap_err();
        assert!(error.contains("different spec"));

        log::append_event(
            &tasks.join("demo"),
            &Event::TaskCreated {
                spec: Spec::default(),
                gates: gate::MANDATORY_V0.to_vec(),
            },
        )
        .unwrap();
        let error = create_task(&tasks, "demo", SPEC).unwrap_err();
        assert!(error.contains("already exists"));
        assert!(error.contains("ev run"));

        fs::remove_dir_all(&root).unwrap();
    }

    fn spec_markdown(title: &str) -> String {
        format!("# {title}\n\n## Goal\ng\n\n## Acceptance\n- a\n\n## Constraints\n- c\n")
    }

    #[test]
    fn queue_refuses_an_existing_task_and_a_duplicate_title() {
        let root = temp_root("queue-check");
        let tasks = root.join("tasks");
        let markdown = spec_markdown("Demo");
        enqueue_spec(&tasks, "demo", &markdown).unwrap();

        let error = enqueue_spec(&tasks, "demo", &markdown).unwrap_err();
        assert!(error.contains("already queued"));

        log::append_event(
            &tasks.join("taken"),
            &Event::TaskCreated {
                spec: Spec::default(),
                gates: gate::MANDATORY_V0.to_vec(),
            },
        )
        .unwrap();
        let error = enqueue_spec(&tasks, "taken", &markdown).unwrap_err();
        assert!(error.contains("already exists"));

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn listing_reports_queued_specs_and_folded_task_phases() {
        let root = temp_root("list");
        let tasks = root.join("tasks");
        enqueue_spec(&tasks, "first", &spec_markdown("First")).unwrap();
        enqueue_spec(&tasks, "second", &spec_markdown("Second")).unwrap();

        let created = spec::parse(&spec_markdown("Abandoned")).unwrap();
        log::append_event(
            &tasks.join("abandoned"),
            &Event::TaskCreated {
                spec: created,
                gates: gate::MANDATORY_V0.to_vec(),
            },
        )
        .unwrap();
        log::append_event(
            &tasks.join("abandoned"),
            &Event::HumanAbandoned {
                reviewer: "owner".into(),
                reason: "stop".into(),
            },
        )
        .unwrap();

        fs::create_dir_all(tasks.join("unstarted")).unwrap();
        fs::write(tasks.join("unstarted/spec.md"), spec_markdown("Unstarted")).unwrap();

        let listing = collect_listing(&tasks).unwrap();
        assert_eq!(
            listing.queued,
            vec![("First".to_string(), None), ("Second".to_string(), None)]
        );
        assert_eq!(
            listing.tasks,
            vec![
                ("abandoned".to_string(), "abandoned".to_string()),
                ("unstarted".to_string(), "unstarted".to_string())
            ]
        );

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn run_spec_rejects_a_missing_template_before_creating_the_task() {
        let root = temp_root("template");
        for dir in [".git", "src", "tasks/templated"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"evengate\"\n").unwrap();
        let spec_path = root.join("tasks/templated/spec.md");
        fs::write(
            &spec_path,
            "# Templated\n\n## Goal\ng\n\n## Acceptance\n- a\n\n## Constraints\n- c\n\n## Template\n- missing\n",
        )
        .unwrap();

        let error = run_spec(&spec_path).unwrap_err();
        assert!(error.contains("template `missing` not found"), "{error}");
        assert!(log::read_events(&root.join("tasks/templated"))
            .unwrap()
            .is_empty());

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn next_takes_one_task_and_leaves_the_rest_queued() {
        let root = temp_root("next");
        let tasks = root.join("tasks");
        enqueue_spec(&tasks, "first", &spec_markdown("First")).unwrap();
        enqueue_spec(&tasks, "second", &spec_markdown("Second")).unwrap();

        let (id, task_dir) = take_next(&tasks).unwrap().unwrap();
        assert_eq!(id, "first");
        assert_eq!(
            fs::read_to_string(task_dir.join("spec.md")).unwrap(),
            spec_markdown("First")
        );
        assert_eq!(queue::read(&tasks).unwrap().len(), 1);

        let (id, task_dir) = take_next(&tasks).unwrap().unwrap();
        assert_eq!(id, "second");
        assert!(task_dir.join("spec.md").exists());
        assert!(queue::read(&tasks).unwrap().is_empty());
        assert!(take_next(&tasks).unwrap().is_none());

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn next_leaves_the_queue_when_the_first_task_cannot_be_created() {
        let root = temp_root("next-conflict");
        let tasks = root.join("tasks");
        enqueue_spec(&tasks, "first", &spec_markdown("First")).unwrap();
        log::append_event(
            &tasks.join("first"),
            &Event::TaskCreated {
                spec: Spec::default(),
                gates: gate::MANDATORY_V0.to_vec(),
            },
        )
        .unwrap();

        let error = take_next(&tasks).unwrap_err();
        assert!(error.contains("already exists"));
        assert_eq!(queue::read(&tasks).unwrap().len(), 1);

        fs::remove_dir_all(&root).unwrap();
    }
}
