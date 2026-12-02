use advent::prelude::*;

fn count_nums(input: impl IntoIterator<Item = u64>) -> Vec<(u64, u64)> {
    let mut count = HashMap::<u64, u64>::new();

    for i in input {
        *count.entry(i).or_default() += 1;
    }

    count.into_iter().collect()
}

#[part_one]
fn part_one(input: List<u64, TermWith<NewLine>>) -> u64 {
    let mut count: Vec<_> = count_nums(input);
    count.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    count[0].0 * count[1].0 * count[2].0
}

#[part_two]
fn part_two(input: List<u64, TermWith<NewLine>>) -> u64 {
    let mut count: Vec<_> = count_nums(input);
    count.sort_by_key(|(_, count)| *count);
    count[0].0 * count[1].0 * count[2].0
}

harness!(part_1: 76923790, part_2: 117046800);
