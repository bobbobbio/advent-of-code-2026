use advent::prelude::*;

#[derive(HasParser)]
enum Cell {
    #[parse(string = "#")]
    Tree,
    #[parse(string = ".")]
    Empty,
}

impl Cell {
    fn is_tree(&self) -> bool {
        matches!(self, Self::Tree)
    }
}

fn check_for_square(
    map: &Grid<Cell>,
    y: usize,
    x1: usize,
    cell1: &Cell,
    x2: usize,
    cell2: &Cell,
) -> bool {
    if cell1.is_tree() && cell2.is_tree() {
        let distance = x2 - x1;
        if y + distance < map.height() {
            let bottom_row = map.row(y + distance);
            if bottom_row[x1].is_tree() && bottom_row[x2].is_tree() {
                return true;
            }
        }
    }
    false
}

#[part_one]
fn part_one(map: Grid<Cell>) -> u64 {
    let mut count = 0;
    for (y, row) in map.rows().enumerate() {
        for (x1, cell1) in row.iter().enumerate() {
            for (x2, cell2) in row.iter().enumerate().skip(x1 + 1) {
                count += check_for_square(&map, y, x1, cell1, x2, cell2) as u64;
            }
        }
    }

    count
}

fn is_tree(map: &Grid<Cell>, y: usize, x: usize) -> bool {
    if y >= map.height() || x >= map.width() {
        return false;
    }

    map[y][x].is_tree()
}

fn check_for_square2(map: &Grid<Cell>, t1_y: usize, t1_x: usize, t2_y: usize, t2_x: usize) -> bool {
    let Some(x) = t2_x.checked_sub(t1_x) else {
        return false;
    };
    let Some(y) = t2_y.checked_sub(t1_y) else {
        return false;
    };
    if x == 0 {
        return false;
    }

    let br_y = t2_y + x;
    let Some(br_x) = t2_x.checked_sub(y) else {
        return false;
    };

    let bl_y = t1_y + x;
    let Some(bl_x) = t1_x.checked_sub(y) else {
        return false;
    };

    is_tree(map, br_y, br_x) && is_tree(map, bl_y, bl_x)
}

#[part_two]
fn part_two(map: Grid<Cell>) -> u64 {
    let mut trees = vec![];

    for (y, x) in map.positions() {
        if map[y][x].is_tree() {
            trees.push((y, x));
        }
    }

    let mut count = 0;
    for (t_i, tree1) in trees.iter().enumerate() {
        for tree2 in &trees[(t_i + 1)..] {
            count += check_for_square2(&map, tree1.0, tree1.1, tree2.0, tree2.1) as u64;
        }
    }

    count
}

harness!(part_1: 331, part_2: 1369);
