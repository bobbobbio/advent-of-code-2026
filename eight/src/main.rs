use advent::prelude::*;

#[derive(HasParser, Debug)]
#[parse(sep_by = "\n")]
struct Input {
    #[parse(before = "Seed: ")]
    seed: NotWhitespace,
    #[parse(before = "Password start: ")]
    password_start: u32,
    #[parse(before = "Password length: ")]
    password_length: u32,
}

#[part_one]
fn part_one(input: Input) -> String {
    let mut password = input.seed.0;

    let final_range = (input.password_start - 1) as usize
        ..(input.password_start - 1 + input.password_length) as usize;

    let mut n = 1;
    while final_range.end > password.len() {
        let snip = password[(n - 1)..(2 * n - 1)].to_string();
        password.extend(snip.chars().rev());
        n += 1;
    }
    password[final_range].to_string()
}

struct RevStringSegment {
    start: usize,
    end: usize,
}

impl RevStringSegment {
    fn len(&self) -> usize {
        self.end - self.start
    }
}

struct SparseString {
    base: String,
    segments: Vec<RevStringSegment>,
    length: usize,
}

impl SparseString {
    fn get_range(&self, range: std::ops::Range<usize>) -> String {
        range.map(|i| self.get_char(i)).collect()
    }

    fn get_char(&self, i: usize) -> char {
        if i < self.base.len() {
            self.base.chars().nth(i).unwrap()
        } else {
            let mut n = self.base.len();
            for seg in &self.segments {
                if i < n + seg.len() {
                    return self.get_char(seg.end - (i - n) - 1);
                }
                n += seg.len();
            }
            panic!("{i} not found");
        }
    }

    fn len(&self) -> usize {
        self.length
    }
}

#[part_two]
fn part_two(input: Input) -> String {
    let mut password = SparseString {
        base: input.seed.0.clone(),
        segments: vec![],
        length: input.seed.0.len(),
    };

    let start = (input.password_start - 1) as usize + 10_000_000_000_0000usize;
    let final_range = start..(start + input.password_length as usize);

    let mut n = 1;
    while final_range.end > password.len() {
        password.segments.push(RevStringSegment {
            start: (n - 1),
            end: (2 * n - 1),
        });
        password.length += n;
        n += 1;
    }

    password.get_range(final_range)
}

harness!(part_1: "hnnrsmtrnbhrpsmh", part_2: "shmtrnbpprhmtbps");
