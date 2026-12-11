use advent::prelude::*;

#[derive(HasParser, Debug)]
enum Button {
    #[parse(before = "[*", after = "]")]
    Multiply(u32),
    #[parse(before = "[/", after = "]")]
    Divide(u32),
    #[parse(before = "[", sep_by = "->", after = "]")]
    Replace(u32, u32),
    #[parse(before = "[", after = "]")]
    SetValue(u32),
    #[parse(string = "[oct]")]
    Octal,
    #[parse(string = "[bksp]")]
    Backspace,
}

fn to_digits(mut value: u32) -> impl Iterator<Item = u32> {
    let mut v = vec![value % 10];
    value /= 10;
    while value > 0 {
        v.push(value % 10);
        value /= 10;
    }
    v.reverse();

    v.into_iter()
}

#[test]
fn to_digits_test() {
    assert_eq!(to_digits(0).collect::<Vec<_>>(), vec![0]);
    assert_eq!(to_digits(5).collect::<Vec<_>>(), vec![5]);
    assert_eq!(to_digits(12).collect::<Vec<_>>(), vec![1, 2]);
    assert_eq!(to_digits(14).collect::<Vec<_>>(), vec![1, 4]);
    assert_eq!(to_digits(34).collect::<Vec<_>>(), vec![3, 4]);
    assert_eq!(to_digits(104).collect::<Vec<_>>(), vec![1, 0, 4]);
}

fn from_digits(iter: impl Iterator<Item = u32>) -> u32 {
    let mut value = 0;
    for i in iter {
        value *= 10;
        value += i;
    }
    value
}

#[test]
fn from_digits_test() {
    assert_eq!(from_digits([0].into_iter()), 0);
    assert_eq!(from_digits([5].into_iter()), 5);
    assert_eq!(from_digits([12].into_iter()), 12);
    assert_eq!(from_digits([14].into_iter()), 14);
    assert_eq!(from_digits([34].into_iter()), 34);
    assert_eq!(from_digits([104].into_iter()), 104);
}

impl Button {
    fn apply(&self, value: u32) -> u32 {
        match self {
            Self::Multiply(v) => value * v,
            Self::SetValue(v) => value * 10 + v,
            Self::Divide(v) => value / v,
            Self::Replace(a, b) => {
                from_digits(to_digits(value).map(|d| if d == *a { *b } else { d }))
            }
            Self::Octal => format!("{value:o}").parse().unwrap(),
            Self::Backspace => value / 10,
        }
    }
}

#[part_one]
fn part_one(buttons: List<Button, SepBy<Space>>) -> u32 {
    let mut values = HashSet::new();

    for button1 in &buttons {
        let value1 = button1.apply(0);
        for button2 in &buttons {
            let value2 = button2.apply(value1);
            for button3 in &buttons {
                let v = button3.apply(value2);
                values.insert(v);
            }
        }
    }

    values.into_iter().sum()
}

fn explore_button_presses(
    values: &mut HashSet<u32>,
    buttons: &List<Button, SepBy<Space>>,
    value: u32,
) {
    for button in buttons {
        let new_value = button.apply(value);
        if new_value == 0 || new_value.ilog10() < 4 {
            if values.insert(new_value) {
                explore_button_presses(values, buttons, new_value);
            }
        }
    }
}

#[part_two]
fn part_two(buttons: List<Button, SepBy<Space>>) -> u32 {
    let mut values = HashSet::new();
    explore_button_presses(&mut values, &buttons, 0);

    values.into_iter().sum()
}

harness!(part_1: 24948, part_2: 37933554);
