use myers_diff::unified;
use std::process::ExitCode;
use std::{env, fs};

fn main() -> ExitCode {
    let mut context = 3usize;
    let mut files = Vec::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "-U" {
            match args.next().and_then(|v| v.parse().ok()) {
                Some(n) => context = n,
                None => {
                    eprintln!("mdiff: -U needs a number");
                    return ExitCode::from(2);
                }
            }
        } else {
            files.push(arg);
        }
    }
    if files.len() != 2 {
        eprintln!("usage: mdiff [-U N] OLD NEW");
        return ExitCode::from(2);
    }
    let read = |p: &str| fs::read_to_string(p).map_err(|e| eprintln!("mdiff: {p}: {e}"));
    let (Ok(old), Ok(new)) = (read(&files[0]), read(&files[1])) else {
        return ExitCode::from(2);
    };
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let out = unified(&a, &b, &files[0], &files[1], context);
    print!("{out}");
    // Like diff(1): 0 = identical, 1 = differences.
    ExitCode::from(u8::from(!out.is_empty()))
}
