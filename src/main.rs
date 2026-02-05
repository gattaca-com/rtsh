mod config;
mod tsh;

use clap::Parser;
use clap_complete::Shell;
use inquire::Select;
use std::process::ExitCode;

#[derive(Parser)]
#[command(version, about = "Fuzzy-matching SSH via Teleport's tsh")]
struct Args {
    /// Machine to connect to (fuzzy matched)
    machine: Option<String>,

    /// Override username
    #[arg(short, long)]
    user: Option<String>,

    /// Generate shell completions
    #[arg(long, value_name = "SHELL")]
    completions: Option<Shell>,

    /// List machines (for shell completion)
    #[arg(long, hide = true)]
    list_machines: bool,
}

fn print_completions(shell: Shell) {
    let script = match shell {
        Shell::Bash => {
            r#"_rtsh() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    local prev="${COMP_WORDS[COMP_CWORD-1]}"

    case "$prev" in
        -u|--user)
            return 0
            ;;
        --completions)
            COMPREPLY=($(compgen -W "bash zsh fish" -- "$cur"))
            return 0
            ;;
    esac

    if [[ "$cur" == -* ]]; then
        COMPREPLY=($(compgen -W "-u --user --completions -h --help -V --version" -- "$cur"))
    else
        COMPREPLY=($(compgen -W "$(rtsh --list-machines 2>/dev/null)" -- "$cur"))
    fi
}
complete -F _rtsh rtsh"#
        }

        Shell::Zsh => {
            r#"#compdef rtsh

_rtsh() {
    local -a machines
    local -a opts

    opts=(
        '-u[Override username]:username:'
        '--user[Override username]:username:'
        '--completions[Generate shell completions]:shell:(bash zsh fish)'
        '-h[Show help]'
        '--help[Show help]'
        '-V[Show version]'
        '--version[Show version]'
    )

    _arguments -s $opts '*:machine:->machines'

    case "$state" in
        machines)
            machines=(${(f)"$(rtsh --list-machines 2>/dev/null)"})
            compadd -a machines
            ;;
    esac
}

_rtsh "$@""#
        }

        Shell::Fish => {
            r#"complete -c rtsh -f
complete -c rtsh -s u -l user -d 'Override username' -r
complete -c rtsh -l completions -d 'Generate shell completions' -ra 'bash zsh fish'
complete -c rtsh -s h -l help -d 'Show help'
complete -c rtsh -s V -l version -d 'Show version'
complete -c rtsh -n 'not __fish_seen_subcommand_from (rtsh --list-machines 2>/dev/null)' \
    -a '(rtsh --list-machines 2>/dev/null)' -d 'Machine'"#
        }

        _ => {
            eprintln!("unsupported shell");
            return;
        }
    };
    println!("{script}");
}

fn fuzzy_match<'a>(query: &str, machines: &'a [String]) -> Option<&'a str> {
    let query_lower = query.to_lowercase();

    // Exact match first
    if let Some(m) = machines.iter().find(|m| m.eq_ignore_ascii_case(query)) {
        return Some(m);
    }

    // Prefix match
    if let Some(m) = machines
        .iter()
        .find(|m| m.to_lowercase().starts_with(&query_lower))
    {
        return Some(m);
    }

    // Contains match
    machines
        .iter()
        .find(|m| m.to_lowercase().contains(&query_lower))
        .map(|s| s.as_str())
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if let Some(shell) = args.completions {
        print_completions(shell);
        return Ok(());
    }

    if args.list_machines {
        for m in tsh::list_machines()? {
            println!("{m}");
        }
        return Ok(());
    }

    let username = match args.user {
        Some(u) => u,
        None => match config::load() {
            Some(cfg) => cfg.username,
            None => {
                let username = config::prompt_username()?;
                config::save(&config::Config {
                    username: username.clone(),
                })?;
                username
            }
        },
    };

    let machines = tsh::list_machines()?;
    if machines.is_empty() {
        return Err("no machines found".into());
    }

    let target = match args.machine {
        Some(query) => fuzzy_match(&query, &machines)
            .ok_or_else(|| format!("no machine matching '{query}'"))?
            .to_string(),
        None => Select::new("Select machine:", machines).prompt()?,
    };

    Err(tsh::ssh(&username, &target).into())
}

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
