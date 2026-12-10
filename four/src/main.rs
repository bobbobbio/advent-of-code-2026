use advent::prelude::*;

#[derive(HasParser, PartialEq, Eq, Debug, Clone, Copy)]
enum Color {
    #[parse(string = "r")]
    Red,
    #[parse(string = "o")]
    Orange,
    #[parse(string = "y")]
    Yellow,
    #[parse(string = "g")]
    Green,
    #[parse(string = "b")]
    Blue,
    #[parse(string = "v")]
    Violet,
    #[parse(string = "?")]
    Unknown,
}

fn find_min_instr(line: &List<Color, Nil>) -> u32 {
    'outer: for seq_len in 1..=line.len() {
        let height = line.len().div_ceil(seq_len);
        for x in 0..seq_len {
            let column: Vec<_> = (0..height)
                .filter_map(|y| {
                    let idx = y * seq_len + x;
                    if idx < line.len() && line[idx] != Color::Unknown {
                        Some(line[idx])
                    } else {
                        None
                    }
                })
                .collect();

            if !column.iter().all(|v| *v == column[0]) {
                continue 'outer;
            }
        }
        return seq_len as u32;
    }

    panic!("no solution");
}

#[part_one]
fn part_one(input: List<List<Color, Nil>, TermWith<NewLine>>) -> u32 {
    input.iter().map(find_min_instr).sum()
}

#[part_two]
fn part_two(input: List<List<Color, Nil>, TermWith<NewLine>>) -> u32 {
    let mut new_line = List::new();
    for line in input {
        new_line.extend(line);
    }
    find_min_instr(&new_line)
}

harness!(part_1: 8005, part_2: 1965);
