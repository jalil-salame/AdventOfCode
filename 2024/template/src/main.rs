use miette::{Context, IntoDiagnostic, Result};

const INPUT_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input");

fn problem_1(_input: &str) -> u64 {
    todo!()
}

fn problem_2(_input: &str) -> u64 {
    todo!()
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

    const EXAMPLE_INPUT: &str = r#""#;

    #[test]
    fn problem_1_example() -> miette::Result<()> {
        assert_eq!(problem_1(EXAMPLE_INPUT)?, 0);
        Ok(())
    }

    #[test]
    fn problem_1_actual() -> miette::Result<()> {
        assert_eq!(problem_1(&read_input()?)?, 0);
        Ok(())
    }

    #[test]
    #[ignore = "not yet implemented"]
    fn problem_2_example() -> miette::Result<()> {
        assert_eq!(problem_2(EXAMPLE_INPUT)?, 0);
        Ok(())
    }

    #[test]
    #[ignore = "not yet implemented"]
    fn problem_2_actual() -> miette::Result<()> {
        assert_eq!(problem_2(&read_input()?)?, 0);
        Ok(())
    }
}
