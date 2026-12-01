use std::io::{self, Read};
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
    while !lines.is_empty() {
        let stride = lines.len().div_ceil(partitions);
        let found = (0..lines.len()).step_by(stride).find_map(|start| {
            let end = (start + stride).min(lines.len());
            let candidate: Vec<_> = lines[..start]
                .iter()
                .chain(&lines[end..])
                .copied()
                .collect();
            candidate.concat().contains(marker).then_some(candidate)
        });
        if let Some(candidate) = found {
            lines = candidate;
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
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
            run(include_str!("../examples/input.txt"), &["FAIL".to_owned()]).unwrap(),
            "FAIL check 17\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("nothing to reduce\n", &["FAIL".to_owned()]).is_err());
    }
}
