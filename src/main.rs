#![forbid(unsafe_code)]
use sigmaos_mv::move_file;
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: mv [OPTION]... SOURCE DEST\n  or:  mv [OPTION]... SOURCE... DIRECTORY\n\nRename SOURCE to DEST, or move SOURCE(s) to DIRECTORY.\n\n  -f, --force           do not prompt before overwriting\n  -i, --interactive     prompt before overwrite\n  -n, --no-clobber      do not overwrite an existing file\n  -u, --update          move only when the SOURCE file is newer\n                        than the destination file or when the\n                        destination file is missing\n  -v, --verbose         explain what is being done\n  -b                    like --backup but does not accept an argument\n  -S, --suffix=SUFFIX   override the usual backup suffix\n  -T, --no-target-directory  treat DEST as a normal file\n      --target-directory     treat DEST as a directory\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version") {
        println!("mv (SigmaOS) 0.1.0");
        return ExitCode::SUCCESS;
    }
    let mut recursive = false;
    let mut files: Vec<String> = Vec::new();
    for a in &args {
        match a.as_str() {
            "-r" | "-R" | "--recursive" => recursive = true,
            "-f"
            | "--force"
            | "-i"
            | "--interactive"
            | "-n"
            | "--no-clobber"
            | "-u"
            | "--update"
            | "-v"
            | "--verbose"
            | "-b"
            | "-T"
            | "--no-target-directory"
            | "--target-directory" => {}
            s if s.starts_with('-') && s.len() > 1 => {
                let mut ok = true;
                for c in s[1..].chars() {
                    match c {
                        'r' | 'R' => recursive = true,
                        'f' | 'i' | 'n' | 'u' | 'v' | 'b' | 'T' => {}
                        _ => ok = false,
                    }
                }
                if !ok {
                    eprintln!("mv: invalid option -- '{}'", &s[1..2]);
                    eprintln!("Try 'mv --help' for more information.");
                    return ExitCode::from(1);
                }
            }
            _ => files.push(a.clone()),
        }
    }
    if files.len() < 2 {
        eprintln!("mv: missing destination file operand");
        eprintln!("Try 'mv --help' for more information.");
        return ExitCode::from(1);
    }
    let (sources, dest) = files.split_at(files.len() - 1);
    let dest = &dest[0];
    let mut status = ExitCode::SUCCESS;
    if sources.len() > 1 {
        if !std::path::Path::new(dest).is_dir() {
            eprintln!("mv: target '{dest}' is not a directory");
            return ExitCode::from(1);
        }
        for s in sources {
            if let Err(e) = move_file(s, dest, recursive) {
                eprintln!("mv: cannot move '{s}': {e}");
                status = ExitCode::from(1);
            }
        }
    } else {
        if let Err(e) = move_file(&sources[0], dest, recursive) {
            eprintln!("mv: cannot move '{}' to '{dest}': {}", sources[0], e);
            status = ExitCode::from(1);
        }
    }
    status
}
