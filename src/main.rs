mod app;
mod art;
mod bus;
mod chat;
mod dashboard;
mod draw;
mod hub;
mod i18n;
mod inbox;
mod launcher;
mod lyrics;
mod model;
mod monitor;
mod native;
mod reminders;
mod spectrum;
#[cfg(test)]
mod tests;
mod tools;
mod transfer;
mod usage;
mod weather;

use std::{env, path::Path, process::ExitCode};

#[derive(Clone, Copy)]
struct Options {
    tool: Option<&'static std::ffi::CStr>,
    demo: bool,
    end_demo: bool,
    standalone: bool,
    wechat_status: bool,
    glow: f64,
    online: bool,
}
fn run() -> Result<(), String> {
    if env::args().nth(1).as_deref() == Some("--appearance-preview") {
        return draw::preview::appearance(&env::args().skip(2).collect::<Vec<_>>());
    }
    let mut opts = Options {
        tool: None,
        demo: false,
        end_demo: false,
        standalone: false,
        wechat_status: false,
        glow: 0.60,
        online: true,
    };
    let mut args = env::args().skip(1);
    let mut output = None;
    let mut motion = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--files" | "--monitor" | "--ai" | "--focus" | "--clipboard" | "--inbox"
            | "--agenda" | "--transfers" | "--devices" | "--music" | "--launcher" | "--weather"
            | "--dashboard" | "--close" => {
                if opts.tool.is_some() {
                    return Err("Choose one panel".into());
                }
                opts.tool = Some(match arg.as_str() {
                    "--files" => c"files",
                    "--monitor" => c"monitor",
                    "--ai" => c"ai",
                    "--focus" => c"focus",
                    "--clipboard" => c"clipboard",
                    "--inbox" => c"inbox",
                    "--agenda" => c"agenda",
                    "--devices" => c"devices",
                    "--transfers" => c"transfers",
                    "--music" => c"music",
                    "--launcher" => c"launcher",
                    "--weather" => c"weather",
                    "--dashboard" => c"dashboard",
                    _ => c"close",
                });
            }
            "--settings" => {
                let status = std::process::Command::new("gnome-extensions")
                    .args(["prefs", "island@local"])
                    .status()
                    .map_err(|e| e.to_string())?;
                return if status.success() {
                    Ok(())
                } else {
                    Err("无法打开 GNOME 扩展设置".into())
                };
            }
            "--demo" => opts.demo = true,
            "--end-demo" => opts.end_demo = true,
            "--standalone-demo" => opts.standalone = true,
            "--wechat-status" | "--chat-status" => opts.wechat_status = true,
            "--offline" => opts.online = false,
            "--glow" => {
                opts.glow = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .filter(|x| (0.0..=1.0).contains(x))
                    .ok_or("Expected --glow 0.0–1.0")?
            }
            "--render" => output = Some(args.next().ok_or("Expected --render DIRECTORY")?),
            "--render-effects" => {
                motion = Some(args.next().ok_or("Expected --render-effects DIRECTORY")?)
            }
            "-h" | "--help" => {
                println!(
                    "RippleBar {}\n  island [--glow 0.6] [--offline]\n  island --settings | --files | --monitor | --ai | --close\n  island --demo | --end-demo\n  island --standalone-demo\n  island --chat-status (alias --wechat-status)\n  island --render DIRECTORY | --render-effects DIRECTORY",
                    env!("CARGO_PKG_VERSION")
                );
                println!(
                    "  island --focus | --clipboard | --inbox | --agenda | --devices | --transfers | --music | --launcher | --weather | --dashboard"
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown option: {arg}")),
        }
    }
    if [
        opts.demo,
        opts.end_demo,
        opts.standalone,
        opts.wechat_status,
        output.is_some(),
        motion.is_some(),
        opts.tool.is_some(),
    ]
    .into_iter()
    .filter(|v| *v)
    .count()
        > 1
    {
        return Err("Choose a single preview mode".into());
    }
    if let Some(dir) = output {
        return draw::render(Path::new(&dir), opts.glow).map_err(|e| e.to_string());
    }
    if let Some(dir) = motion {
        return draw::preview::render(Path::new(&dir), opts.glow).map_err(|e| e.to_string());
    }
    app::launch(opts)
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Island: {e}");
            ExitCode::FAILURE
        }
    }
}
