//! SigmaOS-talend CLI — front-end over the `SigmaOS_talend` integration library.
//!
//! Commands: status, jobs, launch [workspace].
//! `launch` starts Talend Studio/Open Studio and needs a session.

use SigmaOS_talend::{Talend, TalendConfig};
use std::process::exit;

fn usage() -> ! {
    eprintln!("Usage: sigmaos-talend <command> [args]");
    eprintln!("Commands:");
    eprintln!("  status               Detection + workspace/job paths");
    eprintln!("  jobs                 List job definitions");
    eprintln!("  launch [workspace]   Open Talend (default workspace dir)");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let cfg = TalendConfig::new();
    let app = Talend::detect().ok();

    match args[0].as_str() {
        "status" => {
            match &app {
                Some(t) => println!("installed: yes ({})", t.launcher_path().display()),
                None => println!("installed: no"),
            }
            println!("workspace: {}", cfg.workspace_path.display());
            println!("jobs:      {}", cfg.job_path.display());
        }
        "jobs" => match cfg.list_jobs() {
            Ok(list) => {
                if list.is_empty() {
                    println!("(no jobs in {})", cfg.job_path.display());
                }
                for p in list {
                    println!("{}", p.display());
                }
            }
            Err(e) => {
                eprintln!("sigmaos-talend: {e}");
                exit(1);
            }
        },
        "launch" => {
            let ws = args
                .get(1)
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| cfg.workspace_path.clone());
            let app = app.unwrap_or_else(|| {
                eprintln!("sigmaos-talend: not installed");
                exit(1);
            });
            match app.launch(&ws) {
                Ok(child) => println!("launched (pid {})", child.id()),
                Err(e) => {
                    eprintln!("sigmaos-talend: {e}");
                    exit(1);
                }
            }
        }
        _ => usage(),
    }
}
