use itertools::Itertools;
use miette::{Context, IntoDiagnostic, Result};

const INPUT_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input");

trait SliceExt {
    fn all_but_one(&self, f: impl FnMut(u32, u32) -> bool) -> (bool, Option<usize>);

    fn skip_nth(&self, nth: usize) -> impl Iterator<Item = &u32> + Clone;
}

impl SliceExt for &[u32] {
    fn all_but_one(&self, mut f: impl FnMut(u32, u32) -> bool) -> (bool, Option<usize>) {
        let mut error = None;
        for (ix, (a, b)) in self.iter().copied().tuple_windows().enumerate() {
            if !f(a, b) {
                if error.is_some() {
                    return (false, error);
                } else {
                    error = Some(ix);
                }
            }
        }
        (true, error)
    }

    fn skip_nth(&self, nth: usize) -> impl Iterator<Item = &u32> + Clone {
        self.iter()
            .enumerate()
            .filter_map(move |(ix, v)| (ix != nth).then_some(v))
    }
}

fn safe_report<'a>(report: impl IntoIterator<Item = &'a u32> + Clone) -> bool {
    (report.clone().into_iter().is_sorted_by(|&a, &b| a < b)
        || report.clone().into_iter().is_sorted_by(|&a, &b| a > b))
        && report
            .into_iter()
            .copied()
            .tuple_windows()
            .all(|(a, b)| (1..=3).contains(&a.abs_diff(b)))
}

fn safe_report_if_one_is_removed(report: &[u32]) -> bool {
    let to_remove = match report.all_but_one(|a, b| a < b) {
        (true, ix) => ix,
        (false, _) => match report.all_but_one(|a, b| a > b) {
            (true, ix) => ix,
            (false, _) => return false,
        },
    };

    if let Some(index) = to_remove {
        if safe_report(report.skip_nth(index)) {
            return true;
        }
        return safe_report(report.skip_nth(index + 1));
    }

    report[1..]
        .iter()
        .copied()
        .tuple_windows()
        .all(|(a, b)| (1..=3).contains(&a.abs_diff(b)))
        || report[..report.len() - 1]
            .iter()
            .copied()
            .tuple_windows()
            .all(|(a, b)| (1..=3).contains(&a.abs_diff(b)))
}

fn reports(input: &str) -> Vec<Vec<u32>> {
    input
        .lines()
        .map(|line| {
            line.split(' ')
                .map(|s| s.parse().expect("invalid u32"))
                .collect::<Vec<u32>>()
        })
        .collect_vec()
}

fn problem_1(input: &str) -> u64 {
    reports(input)
        .iter()
        .map(Vec::as_slice)
        .filter(|&report| safe_report(report))
        .count() as u64
}

fn problem_2(input: &str) -> u64 {
    reports(input)
        .iter()
        .map(Vec::as_slice)
        .filter(|&report| safe_report_if_one_is_removed(report))
        .count() as u64
}

fn main() -> Result<()> {
    miette::set_panic_hook();
    let input = read_input()?;

    println!("Solution to 1: {}", problem_1(&input));
    println!("Solution to 2: {}", problem_2(&input));
    Ok(())
}

fn read_input() -> Result<String> {
    std::fs::read_to_string(INPUT_SRC)
        .into_diagnostic()
        .context("reading input")
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE_INPUT: &str = r#"7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9"#;

    #[test]
    fn problem_1_example() -> miette::Result<()> {
        assert_eq!(problem_1(EXAMPLE_INPUT), 2);
        Ok(())
    }

    #[test]
    fn problem_1_actual() -> miette::Result<()> {
        assert_eq!(problem_1(&read_input()?), 269);
        Ok(())
    }

    #[test]
    fn problem_2_example() -> miette::Result<()> {
        assert_eq!(problem_2(EXAMPLE_INPUT), 4);
        Ok(())
    }

    #[test]
    fn problem_2_actual() -> miette::Result<()> {
        assert_eq!(problem_2(&read_input()?), 337);
        Ok(())
    }
}
