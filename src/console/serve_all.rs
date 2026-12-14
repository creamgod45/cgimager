use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use laravel::console::{Console, Shutdown, command};
use laravel::prelude::*;
use laravel::task;
use tokio::process::{Child, Command};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChildSpec {
    pub name: String,
    pub args: Vec<String>,
    pub critical: bool,
}

#[must_use]
pub fn build_child_specs(
    queues: &str,
    workers: u16,
    without_web: bool,
    without_queue: bool,
    without_schedule: bool,
) -> Vec<ChildSpec> {
    let mut specs = Vec::new();

    if !without_web {
        specs.push(ChildSpec {
            name: "web".to_owned(),
            args: vec!["serve".to_owned()],
            critical: true,
        });
    }

    if !without_queue {
        let queue_arg = format!("--queue={}", queues.trim());
        for index in 1..=workers {
            specs.push(ChildSpec {
                name: format!("worker-{index}"),
                args: vec!["queue:work".to_owned(), queue_arg.clone()],
                critical: false,
            });
        }
    }

    if !without_schedule {
        specs.push(ChildSpec {
            name: "scheduler".to_owned(),
            args: vec!["schedule:work".to_owned()],
            critical: false,
        });
    }

    specs
}

/// Run the HTTP server, queue worker(s), and scheduler together under one supervisor process.
#[command("serve:all", long_running)]
pub async fn serve_all(
    /// Comma-separated queue names passed to `queue:work`.
    #[arg(long, default_value = "search,default")]
    queues: String,
    /// Number of `queue:work` processes to run.
    #[arg(long, default_value_t = 1)]
    workers: u16,
    /// Skip starting the HTTP server (`serve`).
    #[arg(long)]
    without_web: bool,
    /// Skip starting queue worker processes (`queue:work`).
    #[arg(long)]
    without_queue: bool,
    /// Skip starting the scheduler process (`schedule:work`).
    #[arg(long)]
    without_schedule: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let specs = build_child_specs(&queues, workers, without_web, without_queue, without_schedule);
    if specs.is_empty() {
        console.error("沒有任何要啟動的服務（不能同時停用 web、queue 與 schedule）。");
        return Ok(2);
    }

    let exe = std::env::current_exe()?;
    let shutdown = console.trap_shutdown()?;
    let mut children: Vec<Option<Child>> = Vec::with_capacity(specs.len());

    for spec in &specs {
        let child = spawn_child(&exe, spec)?;
        console.info(format!(
            "已啟動 [{}]：{} {}",
            spec.name,
            exe.display(),
            spec.args.join(" ")
        ));
        children.push(Some(child));
    }

    let mut exit_code = 0u8;

    loop {
        let exited = task::select! {
            _ = shutdown.wait() => {
                console.info("收到停止訊號，正在優雅關閉所有子行程...");
                break;
            }
            result = wait_any(&mut children) => result,
        };

        let Some((index, status_code)) = exited else {
            break;
        };

        let spec = &specs[index];
        if spec.critical {
            console.error(format!(
                "核心行程 [{}] 已結束（exit code: {:?}），停止其餘行程。",
                spec.name, status_code
            ));
            exit_code = status_code.and_then(|code| u8::try_from(code).ok()).unwrap_or(1);
            break;
        }

        console.warn(format!(
            "背景行程 [{}] 異常結束（exit code: {:?}），2 秒後自動重啟...",
            spec.name, status_code
        ));

        if wait_or_shutdown(Duration::from_secs(2), &shutdown).await {
            break;
        }

        match spawn_child(&exe, spec) {
            Ok(child) => {
                children[index] = Some(child);
                console.info(format!("已重新啟動 [{}]。", spec.name));
            }
            Err(error) => {
                console.error(format!("重新啟動 [{}] 失敗：{error}", spec.name));
                exit_code = 1;
                break;
            }
        }
    }

    shutdown_children(&mut children).await;
    Ok(exit_code)
}

fn spawn_child(exe: &Path, spec: &ChildSpec) -> laravel::Result<Child> {
    let child = Command::new(exe)
        .args(&spec.args)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()?;
    Ok(child)
}

async fn wait_any(children: &mut [Option<Child>]) -> Option<(usize, Option<i32>)> {
    loop {
        for (index, slot) in children.iter_mut().enumerate() {
            if let Some(child) = slot.as_mut()
                && let Ok(Some(status)) = child.try_wait()
            {
                *slot = None;
                return Some((index, status.code()));
            }
        }
        task::sleep(200.milliseconds()).await;
    }
}

async fn wait_or_shutdown(duration: Duration, shutdown: &Shutdown) -> bool {
    task::select! {
        _ = shutdown.wait() => true,
        _ = tokio::time::sleep(duration) => false,
    }
}

async fn shutdown_children(children: &mut [Option<Child>]) {
    for child in children.iter().flatten() {
        if let Some(pid) = child.id() {
            send_sigterm(pid);
        }
    }

    let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
    for slot in children.iter_mut() {
        let Some(mut child) = slot.take() else {
            continue;
        };
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() || tokio::time::timeout(remaining, child.wait()).await.is_err() {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
    }
}

#[cfg(unix)]
fn send_sigterm(pid: u32) {
    let _ = std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(not(unix))]
fn send_sigterm(_pid: u32) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_specs_include_web_worker_and_scheduler() {
        let specs = build_child_specs("search,default", 1, false, false, false);
        assert_eq!(specs.len(), 3);
        assert_eq!(specs[0].name, "web");
        assert_eq!(specs[0].args, vec!["serve"]);
        assert!(specs[0].critical);
        assert_eq!(specs[1].name, "worker-1");
        assert_eq!(specs[1].args, vec!["queue:work", "--queue=search,default"]);
        assert!(!specs[1].critical);
        assert_eq!(specs[2].name, "scheduler");
        assert_eq!(specs[2].args, vec!["schedule:work"]);
    }

    #[test]
    fn workers_and_opt_out_flags_select_requested_processes() {
        let specs = build_child_specs("high,search", 2, true, false, true);
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].name, "worker-1");
        assert_eq!(specs[1].name, "worker-2");
        assert_eq!(specs[1].args, vec!["queue:work", "--queue=high,search"]);

        assert!(build_child_specs("default", 1, true, true, true).is_empty());
    }
}
