mod input;
use std::io;
use std::process::ExitCode;

fn run(input: &str, args: &[String]) -> Result<String, String> {
    let [marker] = args else {
        return Err("usage: atto-reducer MARKER".into());
    };
    if marker.is_empty() || !input.contains(marker) {
        return Err("initial input does not reproduce the literal marker".into());
    }
    let mut lines: Vec<_> = input.split_inclusive('\n').collect();
    let mut partitions = 2usize;
    let mut work = 0usize;
    let mut bytes = input.len();
    while !lines.is_empty() {
        let stride = lines.len().div_ceil(partitions);
        let mut found = None;
        for start in (0..lines.len()).step_by(stride) {
            let end = (start + stride).min(lines.len());
            work += bytes;
            if work > 64 * 1024 * 1024 {
                return Err("reduction exceeded the 64 MiB candidate work budget".into());
            }
            let candidate: String = lines[..start]
                .iter()
                .chain(&lines[end..])
                .copied()
                .collect();
            if candidate.contains(marker) {
                found = Some((start, end, candidate.len()));
                break;
            }
        }
        if let Some((start, end, length)) = found {
            lines.drain(start..end);
            bytes = length;
            partitions = partitions.saturating_sub(1).max(2);
        } else if partitions >= lines.len() {
            break;
        } else {
            partitions = partitions.saturating_mul(2).min(lines.len())
        }
    }
    Ok(lines.concat())
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../../examples/input.txt"), &["FAIL".to_owned()]).unwrap(),
            "FAIL check 17\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("nothing to reduce\n", &["FAIL".to_owned()]).is_err());
    }
}
