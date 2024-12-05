use miette::{Context, IntoDiagnostic, Result};

const INPUT_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input");

fn problem_1(input: &str) -> Result<u64> {
    let (mut l_list, mut r_list) = input
        .lines()
        .map(|line| {
            let (l, r) = line.split_once(' ').expect(" at least one space");
            (
                l.trim().parse::<u32>().expect("valid u32"),
                r.trim().parse::<u32>().expect("valid u32"),
            )
        })
        .collect::<(Vec<u32>, Vec<u32>)>();

    l_list.sort_unstable();
    r_list.sort_unstable();

    Ok(l_list
        .into_iter()
        .zip(r_list)
        .map(|(l, r)| u64::from(l.abs_diff(r)))
        .sum())
}

fn problem_2(input: &str) -> Result<u64> {
    let (mut l_list, mut r_list) = input
        .lines()
        .map(|line| {
            let (l, r) = line.split_once(' ').expect(" at least one space");
            (
                l.trim().parse::<u32>().expect("valid u32"),
                r.trim().parse::<u32>().expect("valid u32"),
            )
        })
        .collect::<(Vec<u32>, Vec<u32>)>();

    l_list.sort_unstable();
    r_list.sort_unstable();
    let l_list = l_list.as_slice();
    let r_list = r_list.as_slice();

    let mut ix = 0usize;
    let mut score = 0u64;
    while ix < l_list.len() {
        let value = l_list[ix];
        let low = r_list.partition_point(|&x| x < value);
        let l_count = l_list[ix..]
            .iter()
            .copied()
            .position(|x| x > value)
            .unwrap_or(l_list[ix..].len());
        let r_count = r_list[low..]
            .iter()
            .copied()
            .position(|x| x > value)
            .unwrap_or(r_list[low..].len());

        debug_assert!(l_count > 0);
        ix += l_count;
        score += u64::from(value * l_count as u32 * r_count as u32);
    }

    Ok(score)
}

fn main() -> Result<()> {
    miette::set_panic_hook();
    let input = read_input()?;

    println!("Solution to 1: {}", problem_1(&input)?);
    println!("Solution to 2: {}", problem_2(&input)?);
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

    const EXAMPLE_INPUT: &str = r#"3   4
4   3
2   5
1   3
3   9
3   3"#;

    #[test]
    fn problem_1_example() -> miette::Result<()> {
        assert_eq!(problem_1(EXAMPLE_INPUT)?, 11);
        Ok(())
    }

    #[test]
    fn problem_1_actual() -> miette::Result<()> {
        assert_eq!(problem_1(&read_input()?)?, 2_430_334);
        Ok(())
    }

    #[test]
    fn problem_2_example() -> miette::Result<()> {
        assert_eq!(problem_2(EXAMPLE_INPUT)?, 31);
        Ok(())
    }

    #[test]
    fn problem_2_actual() -> miette::Result<()> {
        assert_eq!(problem_2(&read_input()?)?, 28_786_472);
        Ok(())
    }
}
