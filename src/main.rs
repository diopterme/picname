use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use picname::format::Format;
use picname::plan::Group;
use picname::{config, history, media, metadata, plan};

/// 사진·영상 파일 이름을 촬영 날짜·제조사·모델로 바꿉니다.
#[derive(Parser)]
#[command(version, args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[command(flatten)]
    run: RunArgs,
}

#[derive(Subcommand)]
enum Command {
    /// 마지막으로 바꾼 이름을 되돌립니다
    Undo {
        /// 묻지 않고 바로 실행
        #[arg(short, long)]
        yes: bool,
    },
    /// 기본 설정을 보거나 바꿉니다
    Config {
        #[command(subcommand)]
        setting: Setting,
    },
}

#[derive(Subcommand)]
enum Setting {
    /// 이름 형식. 생략하면 지금 형식을 보여줍니다
    Format {
        /// 예: "{date}_{model}_{number}"
        format: Option<Format>,
    },
}

#[derive(Args)]
struct RunArgs {
    /// 파일 또는 폴더 (생략하면 현재 폴더)
    #[arg(default_value = ".")]
    target: PathBuf,
    /// 하위 폴더까지 처리
    #[arg(short, long)]
    recursive: bool,
    /// 미리보기 없이 바로 실행
    #[arg(short, long)]
    yes: bool,
    /// 이 확장자만 처리 (예: arw,dng)
    #[arg(long, value_name = "EXTS", value_delimiter = ',', value_parser = media::parse_ext)]
    only: Vec<String>,
    /// 이 확장자는 빼고 처리 (예: mov,mp4)
    #[arg(long, value_name = "EXTS", value_delimiter = ',', value_parser = media::parse_ext)]
    exclude: Vec<String>,
    /// 이번만 쓸 이름 형식 (예: "{date}_{number}")
    #[arg(long)]
    format: Option<Format>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Command::Undo { yes }) => undo(yes),
        Some(Command::Config {
            setting: Setting::Format { format },
        }) => config_format(format),
        None => rename(&cli.run),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("오류: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn config_format(format: Option<Format>) -> Result<bool> {
    let path = config::default_path()?;
    match format {
        Some(format) => {
            config::save_format(&path, &format)?;
            println!("저장했습니다: {format}");
        }
        None => println!("{}", config::load_format(&path)?),
    }
    Ok(true)
}

/// Ok(false) 는 일부 파일이 실패했다는 뜻이다.
fn rename(args: &RunArgs) -> Result<bool> {
    let format = match &args.format {
        Some(format) => format.clone(),
        None => config::load_format(&config::default_path()?)?,
    };
    let target = std::path::absolute(&args.target)?;
    let exts = media::select_exts(&args.only, &args.exclude);
    let files = media::collect(&target, args.recursive, &exts)
        .with_context(|| target.display().to_string())?;
    if files.is_empty() {
        println!("처리할 미디어가 없습니다.");
        return Ok(true);
    }

    eprintln!("{}개 파일의 정보를 읽는 중...", files.len());
    let mut items = Vec::new();
    let mut unreadable = 0;
    for path in files {
        match metadata::read(&path) {
            Ok(fields) => items.push((path, fields)),
            Err(e) => {
                unreadable += 1;
                eprintln!("  건너뜀: {} ({e:#})", path.display());
            }
        }
    }

    let groups = plan::plan(&items, &format)?;
    if groups.is_empty() {
        println!("바꿀 파일이 없습니다.");
        return Ok(unreadable == 0);
    }
    if !args.yes && !confirm(&groups) {
        println!("취소했습니다.");
        return Ok(true);
    }

    let log = history::save(&history::default_dir()?, &groups)
        .context("되돌리기 기록을 저장할 수 없어 중단했습니다")?;
    let errors = history::run(&groups);
    report(groups.len() - errors.len(), &errors);
    if !errors.is_empty() {
        history::keep_moved(&log, &groups)
            .with_context(|| format!("기록을 정리할 수 없습니다 {}", log.display()))?;
    }
    if log.exists() {
        println!("되돌리려면: picname undo");
    }
    Ok(errors.is_empty() && unreadable == 0)
}

/// Ok(false) 는 되돌리지 못한 파일이 있어 기록을 남겼다는 뜻이다.
fn undo(yes: bool) -> Result<bool> {
    let Some((log, recorded)) = history::latest(&history::default_dir()?)? else {
        println!("되돌릴 기록이 없습니다.");
        return Ok(true);
    };
    let undo = history::undo_plan(&recorded);
    if !undo.groups.is_empty() && !yes && !confirm(&undo.groups) {
        println!("취소했습니다.");
        return Ok(true);
    }
    let failed = history::run(&undo.groups);
    let done = undo.groups.len() - failed.len();
    let errors: Vec<String> = undo.errors.into_iter().chain(failed).collect();
    report(done, &errors);
    if errors.is_empty() && (undo.missing.is_empty() || give_up(&undo.missing, yes)) {
        std::fs::remove_file(&log).with_context(|| format!("기록 삭제 실패 {}", log.display()))?;
        return Ok(true);
    }
    eprintln!(
        "기록을 남겨 두었습니다. 문제를 해결하고 다시 실행하거나, 포기하려면 이 파일을 지우세요:\n  {}",
        log.display()
    );
    Ok(false)
}

/// 없어진 파일을 포기할지 묻는다. 옮겨 둔 것일 수도 있어 -y 로는 포기하지 않는다.
fn give_up(missing: &[PathBuf], yes: bool) -> bool {
    println!("찾을 수 없는 파일이 {}개 있습니다.", missing.len());
    for path in missing {
        println!("  {}", path.display());
    }
    !yes && ask("직접 지운 파일인가요? y 를 누르면 이 기록을 지웁니다.")
}

fn report(done: usize, errors: &[String]) {
    println!("완료: {done}묶음 변경, 실패 {}건", errors.len());
    for message in errors {
        eprintln!("  실패: {message}");
    }
}

/// 미리보기를 보여주고 묻는다.
fn confirm(groups: &[Group]) -> bool {
    let name = |p: &Path| {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    for m in groups.iter().flatten() {
        println!("  {}  →  {}", name(&m.from), name(&m.to));
    }
    println!(
        "\n총 {}개 파일의 이름을 바꿉니다.",
        groups.iter().flatten().count()
    );
    ask("진행할까요?")
}

/// 입력이 없으면(비대화형) 아니요로 본다.
fn ask(question: &str) -> bool {
    print!("{question} [y/N] ");
    let mut answer = String::new();
    io::stdout().flush().is_ok()
        && io::stdin().read_line(&mut answer).is_ok()
        && answer.trim().eq_ignore_ascii_case("y")
}
