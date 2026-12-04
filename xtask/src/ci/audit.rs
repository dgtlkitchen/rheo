//! `cargo xtask ci audit`: where recent CI runs spent their time (WT-097, RQ-72).
//!
//! Reads the last successful runs through `gh api` and splits every job into waiting (queued
//! until a runner took it), setup (checkout, toolchain, caches, installs, image build, post
//! steps) and running (everything else). It prints medians per job, and the wall clock of each
//! push: from the creation of its first run to the end of its last job.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

/// Step names that count as setup, matched without case.
const SETUP: [&str; 10] = [
    "set up",
    "checkout",
    "toolchain",
    "cache",
    "setup",
    "install",
    "python",
    "test image",
    "post ",
    "complete job",
];

/// One successful job.
#[derive(Default)]
struct Job {
    wait: i64,
    total: i64,
    end: i64,
    steps: Vec<(String, i64)>,
}

impl Job {
    fn setup(&self) -> i64 {
        self.steps
            .iter()
            .filter(|(name, _)| is_setup(name))
            .map(|(_, secs)| secs)
            .sum()
    }

    fn running(&self) -> i64 {
        self.steps
            .iter()
            .filter(|(name, _)| !is_setup(name))
            .map(|(_, secs)| secs)
            .sum()
    }
}

/// The runs of one pushed commit.
#[derive(Default)]
struct Push {
    start: i64,
    end: i64,
    workflows: Vec<String>,
}

/// Prints the audit of the last `runs` successful runs.
pub fn run(root: &Path, runs: u32) -> Result<(), String> {
    let list = gh(
        root,
        &format!(
            "repos/{{owner}}/{{repo}}/actions/runs?status=success&per_page={}",
            runs.clamp(1, 100)
        ),
        ".workflow_runs[] | [.id, .name, .event, .head_sha[0:7], (.created_at | fromdate)] | @tsv",
    )?;
    let mut jobs: BTreeMap<(String, String), Vec<Job>> = BTreeMap::new();
    let mut pushes: BTreeMap<String, Push> = BTreeMap::new();
    let mut count = 0_u32;
    for line in list.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let &[id, workflow, event, sha, created] = fields.as_slice() else {
            return Err(format!("unexpected run line from gh: {line}"));
        };
        let created = number(created)?;
        count += 1;
        let found = jobs_of(root, id)?;
        if event == "push" {
            let push = pushes.entry(sha.to_owned()).or_default();
            if push.start == 0 || created < push.start {
                push.start = created;
            }
            push.end = found.iter().map(|(_, j)| j.end).fold(push.end, i64::max);
            push.workflows.push(workflow.to_owned());
        }
        for (name, job) in found {
            jobs.entry((workflow.to_owned(), name))
                .or_default()
                .push(job);
        }
    }
    println!("{count} successful runs. Seconds, medians per job.\n");
    println!("| Workflow | Job | Jobs | Wait | Setup | Running | Total | Biggest steps |");
    println!("|---|---|---|---|---|---|---|---|");
    for ((workflow, name), list) in &jobs {
        let of = |f: fn(&Job) -> i64| median(list.iter().map(f).collect());
        println!(
            "| {workflow} | {name} | {} | {} | {} | {} | {} | {} |",
            list.len(),
            of(|j| j.wait),
            of(Job::setup),
            of(Job::running),
            of(|j| j.total),
            biggest_steps(list),
        );
    }
    println!("\n| Pushed commit | Workflows | Wall clock |");
    println!("|---|---|---|");
    let mut ordered: Vec<_> = pushes.into_iter().collect();
    ordered.sort_by_key(|(_, push)| push.start);
    for (sha, mut push) in ordered {
        push.workflows.sort();
        println!(
            "| {sha} | {} | {} s |",
            push.workflows.join(", "),
            push.end - push.start
        );
    }
    Ok(())
}

/// The successful jobs of run `id`, with their steps.
fn jobs_of(root: &Path, id: &str) -> Result<Vec<(String, Job)>, String> {
    let text = gh(
        root,
        &format!("repos/{{owner}}/{{repo}}/actions/runs/{id}/jobs?per_page=100"),
        r#".jobs[] | select(.conclusion == "success")
           | (["job", .name, ((.started_at | fromdate) - (.created_at | fromdate)),
               ((.completed_at | fromdate) - (.started_at | fromdate)),
               (.completed_at | fromdate)] | @tsv),
             (.steps[] | select(.conclusion == "success")
              | ["step", .name, ((.completed_at | fromdate) - (.started_at | fromdate))] | @tsv)"#,
    )?;
    parse_jobs(&text)
}

fn parse_jobs(text: &str) -> Result<Vec<(String, Job)>, String> {
    let mut jobs: Vec<(String, Job)> = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        match *fields.as_slice() {
            ["job", name, wait, total, end] => jobs.push((
                name.to_owned(),
                Job {
                    // The API's two clocks can disagree by a second.
                    wait: number(wait)?.max(0),
                    total: number(total)?,
                    end: number(end)?,
                    steps: Vec::new(),
                },
            )),
            ["step", name, secs] => {
                let (_, job) = jobs.last_mut().ok_or("gh listed a step before its job")?;
                job.steps.push((name.to_owned(), number(secs)?));
            }
            _ => return Err(format!("unexpected job line from gh: {line}")),
        }
    }
    Ok(jobs)
}

/// The two steps with the highest median, as `name secs s`.
fn biggest_steps(jobs: &[Job]) -> String {
    let mut steps: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for job in jobs {
        for (name, secs) in &job.steps {
            steps.entry(name).or_default().push(*secs);
        }
    }
    let mut medians: Vec<(i64, &str)> = steps
        .into_iter()
        .map(|(name, list)| (median(list), name))
        .collect();
    medians.sort_by(|a, b| b.cmp(a));
    medians
        .iter()
        .take(2)
        .map(|(secs, name)| format!("{name} {secs}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn is_setup(name: &str) -> bool {
    let name = name.to_lowercase();
    SETUP.iter().any(|word| name.contains(word))
}

/// The median, the mean of the two middle values for an even count; 0 for none.
fn median(mut values: Vec<i64>) -> i64 {
    values.sort_unstable();
    let middle = values.len() / 2;
    match (values.get(middle), values.len() % 2) {
        (Some(&high), 0) => i64::midpoint(values.get(middle - 1).copied().unwrap_or(high), high),
        (Some(&value), _) => value,
        (None, _) => 0,
    }
}

fn number(text: &str) -> Result<i64, String> {
    text.parse()
        .map_err(|e| format!("not a number from gh: `{text}`: {e}"))
}

/// `gh api <path> --jq <filter>`.
fn gh(root: &Path, path: &str, filter: &str) -> Result<String, String> {
    let output = Command::new("gh")
        .current_dir(root)
        .args(["api", path, "--jq", filter])
        .output()
        .map_err(|e| format!("cannot run gh: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "gh api {path} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Job, is_setup, median, parse_jobs};

    #[test]
    fn medians() {
        assert_eq!(median(Vec::new()), 0);
        assert_eq!(median(vec![3, 1, 2]), 2);
        assert_eq!(median(vec![4, 1, 2, 9]), 3);
    }

    #[test]
    fn jobs_split_into_setup_and_running() {
        let text = "job\trust\t2\t30\t100\nstep\tRun actions/checkout@v7\t2\n\
                    step\tCache: restore\t5\nstep\tTests\t20\nstep\tPost Run actions/checkout@v7\t1\n";
        let jobs = parse_jobs(text).unwrap_or_default();
        let split: Vec<_> = jobs
            .iter()
            .map(|(name, j)| (name.as_str(), j.wait, Job::setup(j), j.running(), j.total))
            .collect();
        assert_eq!(split, [("rust", 2, 8, 20, 30)]);
        assert!(is_setup("Build the Linux GPU test image"));
        assert!(!is_setup("Build librheo and rheo_itest"));
    }
}
