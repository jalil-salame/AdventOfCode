use std::str::FromStr;

use miette::{Context, IntoDiagnostic, Result};
use winnow::{
    ascii::dec_uint,
    combinator::{alt, delimited, preceded},
    prelude::*,
};

const INPUT_SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input");

#[derive(Debug)]
struct Mul(u32, u32);

impl Mul {
    fn process(self) -> u64 {
        (self.0 * self.1).into()
    }
}

impl FromStr for Mul {
    type Err = ();

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let rest = s.as_bytes();
        let Some(rest) = rest.strip_prefix(b"mul(") else {
            return Err(());
        };
        let len = rest.iter().take_while(|b| b.is_ascii_digit()).count();
        let a = &rest[..len];
        if rest[len] != b',' {
            return Err(());
        }
        let rest = &rest[len + 1..];
        let len = rest
            .iter()
            .copied()
            .take_while(|b| b.is_ascii_digit())
            .count();
        let b = &rest[..len];
        if rest[len] != b')' {
            return Err(());
        }
        Ok(Mul(
            unsafe { std::str::from_utf8_unchecked(a) }
                .parse()
                .map_err(drop)?,
            unsafe { std::str::from_utf8_unchecked(b) }
                .parse()
                .map_err(drop)?,
        ))
    }
}

fn parse(input: &str) -> Vec<Mul> {
    let mut rest = input.as_bytes();
    let mut instructions = Vec::new();
    while let Some(ix) = rest.iter().copied().position(|b| b == b'm') {
        rest = &rest[ix..];
        if let Ok(instr) = unsafe { std::str::from_utf8_unchecked(rest) }.parse() {
            instructions.push(instr);
        }
        rest = &rest[1..];
    }

    instructions
}

#[derive(Debug)]
enum Instr {
    Mul(u32, u32),
    Disable,
    Enable,
}

impl Instr {
    fn parse_mul(input: &mut &str) -> winnow::PResult<Self> {
        preceded(
            "mul",
            delimited(
                "(",
                (dec_uint, ",", dec_uint).map(|(a, _, b)| Instr::Mul(a, b)),
                ")",
            ),
        )
        .parse_next(input)
    }
    fn parse(input: &mut &str) -> winnow::PResult<Self> {
        alt((
            Self::parse_mul,
            "do()".map(|_| Instr::Enable),
            "don't()".map(|_| Instr::Disable),
        ))
        .parse_next(input)
    }
}

fn parse_2(mut input: &str) -> Vec<Instr> {
    let mut instructions = Vec::new();
    while let Some(ix) = input.bytes().position(|b| b == b'm' || b == b'd') {
        input = &input[ix..];
        if let Ok(instr) = Instr::parse(&mut input) {
            instructions.push(instr);
        } else {
            input = &input[1..];
        }
    }

    instructions
}

fn problem_1(input: &str) -> u64 {
    parse(input).into_iter().map(Mul::process).sum()
}

fn problem_2(input: &str) -> u64 {
    let mut enabled = true;
    parse_2(input)
        .into_iter()
        .map(|instr| match instr {
            Instr::Mul(a, b) => {
                if enabled {
                    u64::from(a * b)
                } else {
                    0
                }
            }
            Instr::Disable => {
                enabled = false;
                0
            }
            Instr::Enable => {
                enabled = true;
                0
            }
        })
        .sum()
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

    const EXAMPLE_INPUT: &str =
        r#"xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))"#;

    #[test]
    fn example_parse() -> miette::Result<()> {
        insta::assert_debug_snapshot!(parse(EXAMPLE_INPUT), @r#"
        [
            Mul(
                2,
                4,
            ),
            Mul(
                5,
                5,
            ),
            Mul(
                11,
                8,
            ),
            Mul(
                8,
                5,
            ),
        ]
        "#);
        Ok(())
    }

    #[test]
    fn problem_1_example() -> miette::Result<()> {
        assert_eq!(problem_1(EXAMPLE_INPUT), 161);
        Ok(())
    }

    #[test]
    fn problem_1_actual() -> miette::Result<()> {
        assert_eq!(problem_1(&read_input()?), 164730528);
        Ok(())
    }
    const EXAMPLE_2: &str =
        r"xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";

    #[test]
    fn example_2_parse() -> miette::Result<()> {
        insta::assert_debug_snapshot!(parse_2(EXAMPLE_2), @r#"
        [
            Mul(
                2,
                4,
            ),
            Disable,
            Mul(
                5,
                5,
            ),
            Mul(
                11,
                8,
            ),
            Enable,
            Mul(
                8,
                5,
            ),
        ]
        "#);
        Ok(())
    }

    #[test]
    fn problem_2_example() -> miette::Result<()> {
        assert_eq!(problem_2(EXAMPLE_2), 48);
        Ok(())
    }

    #[test]
    fn problem_2_actual() -> miette::Result<()> {
        assert_eq!(problem_2(&read_input()?), 70478672);
        Ok(())
    }
}
