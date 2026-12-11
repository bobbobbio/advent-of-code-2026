use advent::prelude::*;

#[derive(HasParser)]
#[parse(sep_by = "-")]
struct InputLine {
    from: u32,
    to: List<u32, SepBy<Comma>>,
}

fn build_graph(input: List<InputLine, TermWith<NewLine>>) -> HashMap<u32, Vec<u32>> {
    let mut graph = HashMap::<u32, Vec<u32>>::new();
    for i in input {
        for from in &i.to {
            graph.entry(*from).or_default().push(i.from);
        }
        graph.entry(i.from).or_default().extend(i.to);
    }
    graph
}

fn step_diagonally(
    graph: &HashMap<u32, Vec<u32>>,
    vertex: u32,
    edges: &[u32],
) -> Option<(u32, Vec<u32>)> {
    if edges.len() != 2 {
        return None;
    }

    let mut a_edges: HashSet<u32> = graph[&edges[0]].clone().into_iter().collect();
    a_edges.remove(&vertex);
    let mut b_edges: HashSet<u32> = graph[&edges[1]].clone().into_iter().collect();
    b_edges.remove(&vertex);

    let diag = a_edges.intersection(&b_edges).next().unwrap();

    let diag_edges: HashSet<u32> = graph[diag].clone().into_iter().collect();

    let new_edges: Vec<u32> = diag_edges
        .difference(&edges.into_iter().cloned().collect::<HashSet<u32>>())
        .cloned()
        .collect();

    Some((*diag, new_edges))
}

fn get_diag(mut vertex: u32, mut edges: Vec<u32>, graph: &HashMap<u32, Vec<u32>>) -> Vec<u32> {
    let mut grid_diag = vec![vertex];

    while let Some((new_vertex, new_edges)) = step_diagonally(graph, vertex, &edges) {
        grid_diag.push(new_vertex);
        vertex = new_vertex;
        edges = new_edges;
    }
    grid_diag
}

fn find_center(graph: &HashMap<u32, Vec<u32>>) -> u32 {
    let (first_vertex, first_edges) = graph.iter().find(|(_, edges)| edges.len() == 2).unwrap();
    let grid_diag = get_diag(*first_vertex, first_edges.clone(), graph);
    grid_diag[grid_diag.len() / 2]
}

#[part_one]
fn part_one(input: List<InputLine, TermWith<NewLine>>) -> u32 {
    let graph = build_graph(input);
    find_center(&graph)
}

fn assign_to_diag(diag: &[u32], mut x: i32, mut y: i32, loc: &mut HashMap<u32, (i32, i32)>) {
    for vertex in diag {
        loc.insert(*vertex, (x, y));
        x += 1;
        y += 1;
    }
}

fn find_next_edge(last_vertex: u32, vertex: u32, graph: &HashMap<u32, Vec<u32>>) -> Option<u32> {
    let edges = graph[&vertex].clone();
    edges
        .into_iter()
        .filter(|v| *v != last_vertex)
        .find(|e| graph[e].len() <= 3)
}

fn diag_sweep(
    graph: &HashMap<u32, Vec<u32>>,
    loc: &mut HashMap<u32, (i32, i32)>,
    vertex: u32,
    last_vertex: u32,
    x: i32,
    y: i32,
) -> Option<u32> {
    let edges = graph[&vertex].clone();
    let edges = edges.into_iter().filter(|v| *v != last_vertex).collect();
    let diag = get_diag(vertex, edges, &graph);
    assign_to_diag(&diag, x, y, loc);

    if graph[&vertex].len() == 2 {
        return None;
    }

    find_next_edge(last_vertex, vertex, &graph)
}

fn map_graph(graph: &HashMap<u32, Vec<u32>>) -> HashMap<u32, (i32, i32)> {
    let mut loc = HashMap::new();
    let (first_vertex, first_edges) = graph.iter().find(|(_, edges)| edges.len() == 2).unwrap();
    let diag = get_diag(*first_vertex, first_edges.clone(), graph);

    let (mut x, mut y) = (0, 0);

    assign_to_diag(&diag, x, y, &mut loc);
    let right_edge = first_edges[0];
    let down_edge = first_edges[1];

    let mut last_vertex = *first_vertex;
    let mut vertex = right_edge;
    loop {
        x += 1;

        if let Some(new_vertex) = diag_sweep(graph, &mut loc, vertex, last_vertex, x, y) {
            last_vertex = vertex;
            vertex = new_vertex;
        } else {
            break;
        }
    }

    x = 0;
    y = 0;
    last_vertex = *first_vertex;
    vertex = down_edge;
    loop {
        y += 1;
        if let Some(new_vertex) = diag_sweep(graph, &mut loc, vertex, last_vertex, x, y) {
            last_vertex = vertex;
            vertex = new_vertex;
        } else {
            break;
        }
    }

    loc
}

fn coord_convert(
    (mut x, mut y): (i32, i32),
    rotate: bool,
    horz_flip: bool,
    vert_flip: bool,
    width: i32,
    height: i32,
) -> (i32, i32) {
    if rotate {
        std::mem::swap(&mut x, &mut y);
    }

    if horz_flip {
        x = width - x;
    }
    if vert_flip {
        y = height - y;
    }

    (x, y)
}

fn find_vertex(
    input: List<InputLine, TermWith<NewLine>>,
    samples: &[(u32, (i32, i32))],
    find: u32,
) -> (i32, i32) {
    let graph = build_graph(input);
    let loc = map_graph(&graph);

    let width = loc.values().map(|(x, _)| x).max().unwrap() + 1;
    let height = loc.values().map(|(_, y)| y).max().unwrap() + 1;

    let (mut g_x1, mut g_y1) = loc[&samples[0].0];
    let (mut g_x2, mut g_y2) = loc[&samples[1].0];

    let (s_x1, s_y1) = samples[0].1;
    let (s_x2, s_y2) = samples[1].1;

    let rotate = (s_x1 - s_x2).abs() != (g_x1 - g_x2).abs();

    if rotate {
        std::mem::swap(&mut g_x1, &mut g_y1);
        std::mem::swap(&mut g_x2, &mut g_y2);
    }

    let horz_flip = (s_x1 < s_x2 && g_x1 > g_x2) || (s_x1 > s_x2 && g_x1 < g_x2);
    let vert_flip = (s_y1 < s_y2 && g_y1 > g_y2) || (s_y1 > s_y2 && g_y1 < g_y2);

    let (g_x, g_y) = coord_convert(
        loc[&samples[0].0],
        rotate,
        horz_flip,
        vert_flip,
        width,
        height,
    );

    let (offset_x, offset_y) = (s_x1 - g_x, s_y1 - g_y);

    let (f_x, f_y) = coord_convert(loc[&find], rotate, horz_flip, vert_flip, width, height);

    (f_x + offset_x, f_y + offset_y)
}

#[part_two]
fn part_two(input: List<InputLine, TermWith<NewLine>>) -> String {
    // These are the inputs for example.txt
    // let samples = vec![(1, (11i32, 20i32)), (2, (10i32, 22i32))];
    // let find = 7;

    let samples = vec![(1, (47i32, 30i32)), (2, (29i32, 59i32))];
    let find = 2026;

    let (fd_x, fd_y) = find_vertex(input, &samples, find);
    format!("{fd_x},{fd_y}")
}

harness!(part_1: 1315, part_2: "33,51");
