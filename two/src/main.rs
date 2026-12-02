use advent::prelude::*;
use strum::FromRepr;

#[derive(FromRepr, HasParser, Hash, PartialEq, Eq, Copy, Clone, Debug)]
#[repr(u32)]
enum Waypoint {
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
}

impl Waypoint {
    fn prev(self) -> Self {
        let v = self as u32;
        if v == 0 {
            Self::Violet
        } else {
            Self::from_repr(v - 1).unwrap()
        }
    }
}

#[part_one]
fn part_one(instructions: List<Waypoint, Nil>) -> u32 {
    let mut pos = 0u32;

    for i in instructions {
        let current_color = pos % 6;
        let next_color = i as u32;

        if next_color > current_color {
            pos += next_color - current_color;
        } else {
            pos += 6 - (current_color - next_color);
        }
    }
    pos
}

#[part_two]
fn part_two(instructions: List<Waypoint, Nil>) -> u32 {
    let mut instr_count = HashMap::<Waypoint, u32>::new();
    for i in instructions {
        *instr_count.entry(i).or_default() += 1;
    }

    let mut pos = 0;

    while !instr_count.is_empty() {
        let mut candidate = Waypoint::from_repr(pos % 6).unwrap();

        let mut dist = 6;
        loop {
            if let Some(count) = instr_count.get_mut(&candidate) {
                *count -= 1;
                if *count == 0 {
                    instr_count.remove(&candidate);
                }
                pos += dist;
                break;
            }

            assert!(dist > 0, "failed to find some remaining instruction");
            candidate = candidate.prev();
            dist -= 1;
        }
    }

    pos
}

harness!(part_1: 3883, part_2: 6367);
