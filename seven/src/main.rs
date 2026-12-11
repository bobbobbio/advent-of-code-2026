use advent::prelude::*;

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone)]
struct Location(String);

impl From<String> for Location {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&str> for Location {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl HasParser for Location {
    #[into_parser]
    fn parser() -> _ {
        many1(upper()).map(Self)
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct RelativeDirections {
    x: i32,
    y: i32,
    from: Location,
}

impl HasParser for RelativeDirections {
    #[into_parser]
    fn parser() -> _ {
        (
            optional(char('+')).with(i32::parser()).skip(char(',')),
            optional(char('+')).with(i32::parser()),
            string(" from ").with(Location::parser()),
        )
            .map(|(x, y, from)| Self { x, y, from })
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct BetweenDirections {
    left: Location,
    right: Location,
}

impl BetweenDirections {
    fn new(a: Location, b: Location) -> Self {
        if a < b {
            Self { left: a, right: b }
        } else {
            Self { left: b, right: a }
        }
    }
}

impl HasParser for BetweenDirections {
    #[into_parser]
    fn parser() -> _ {
        (
            string("between ").with(Location::parser()),
            string(" and ").with(Location::parser()),
        )
            .map(|(a, b)| Self::new(a, b))
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct NextToDirections {
    middle: Location,
    side: Location,
}

impl NextToDirections {
    fn new(middle: Location, side: Location) -> Self {
        Self { middle, side }
    }
}

impl HasParser for NextToDirections {
    #[into_parser]
    fn parser() -> _ {
        (
            string("next to ").with(Location::parser()),
            string(" and ").with(Location::parser()),
        )
            .map(|(a, b)| Self::new(a, b))
    }
}

#[derive(HasParser, Debug, PartialEq, Eq, Hash, Clone)]
enum Directions {
    #[parse(before = "at ", sep_by = ",")]
    At(i32, i32),
    From(RelativeDirections),
    Between(BetweenDirections),
    NextTo(NextToDirections),
}

#[derive(HasParser, Debug)]
#[parse(sep_by = " is ")]
struct InputLine {
    location: Location,
    directions: Directions,
}

fn resolve(
    map: &mut LocationMap,
    loc: &Location,
    visited: &mut HashSet<Location>,
) -> Option<(i32, i32)> {
    if !visited.insert(loc.clone()) {
        return None;
    }

    if let Some(coord) = map.resolved.get(loc) {
        visited.remove(loc);
        return Some(*coord);
    }

    if let Some(directions) = map.forwards.get(loc).cloned() {
        for d in &directions {
            let answer = match d {
                Directions::At(x, y) => (*x, *y),
                Directions::From(RelativeDirections { x, y, from }) => {
                    let Some((r_x, r_y)) = resolve(map, from, visited) else {
                        continue;
                    };
                    (r_x + x, r_y + y)
                }
                Directions::Between(BetweenDirections {
                    left: loc_a,
                    right: loc_b,
                }) => {
                    let Some((a_x, a_y)) = resolve(map, loc_a, visited) else {
                        continue;
                    };
                    let Some((b_x, b_y)) = resolve(map, loc_b, visited) else {
                        continue;
                    };
                    (
                        std::cmp::min(a_x, b_x) + (a_x - b_x).abs() / 2,
                        std::cmp::min(a_y, b_y) + (a_y - b_y).abs() / 2,
                    )
                }
                Directions::NextTo(NextToDirections { middle, side }) => {
                    let Some((m_x, m_y)) = resolve(map, middle, visited) else {
                        continue;
                    };
                    let Some((s_x, s_y)) = resolve(map, side, visited) else {
                        continue;
                    };
                    (m_x - (s_x - m_x), m_y - (s_y - m_y))
                }
            };
            visited.remove(loc);
            map.resolved.insert(loc.clone(), answer);
            return Some(answer);
        }

        for d in &directions {
            if let Some(locations) = map.backwards.get(d).cloned() {
                for other_loc in &locations {
                    if let Some(answer) = resolve(map, other_loc, visited) {
                        visited.remove(loc);
                        map.resolved.insert(loc.clone(), answer);
                        return Some(answer);
                    }
                }
            }
        }
    }

    visited.remove(loc);

    None
}

#[derive(Default)]
struct LocationMap {
    forwards: HashMap<Location, Vec<Directions>>,
    backwards: HashMap<Directions, Vec<Location>>,
    resolved: HashMap<Location, (i32, i32)>,
}

fn build_map(input: List<InputLine, TermWith<NewLine>>) -> LocationMap {
    let mut map = LocationMap::default();

    for i in input {
        map.forwards
            .entry(i.location.clone())
            .or_default()
            .push(i.directions.clone());

        match i.directions {
            Directions::Between(BetweenDirections { left, right }) => {
                map.forwards
                    .entry(left.clone())
                    .or_default()
                    .push(Directions::NextTo(NextToDirections::new(
                        i.location.clone(),
                        right.clone(),
                    )));

                map.forwards
                    .entry(right.clone())
                    .or_default()
                    .push(Directions::NextTo(NextToDirections::new(
                        i.location.clone(),
                        left.clone(),
                    )));
            }
            Directions::From(RelativeDirections { x, y, from }) => {
                map.forwards
                    .entry(from.clone())
                    .or_default()
                    .push(Directions::From(RelativeDirections {
                        x: -x,
                        y: -y,
                        from: i.location.clone(),
                    }));
            }
            _ => {}
        }
    }

    for (loc, many_directions) in &map.forwards {
        for directions in many_directions {
            map.backwards
                .entry(directions.clone())
                .or_default()
                .push(loc.clone());
        }
    }

    map
}

#[part_one]
fn part_one(input: List<InputLine, TermWith<NewLine>>) -> String {
    let mut map = build_map(input);
    let mut visited = HashSet::new();
    let (x, y) = resolve(&mut map, &Location::from("SHOVEL"), &mut visited).unwrap();
    format!("{x},{y}")
}

#[part_two]
fn part_two(input: List<InputLine, TermWith<NewLine>>) -> String {
    let mut map = build_map(input);
    let mut visited = HashSet::new();
    let (x, y) = resolve(&mut map, &Location::from("X"), &mut visited).unwrap();
    format!("{x},{y}")
}

harness!(part_1: "19350,11895");
