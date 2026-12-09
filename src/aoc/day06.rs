use std::collections::{HashMap, HashSet, VecDeque};

type Graph = HashMap<usize, HashSet<usize>>;

trait GraphUtils {
    fn parse(input: Vec<String>) -> Self;
    fn bfs(&self, start: usize) -> HashMap<usize, usize>;
}

impl GraphUtils for Graph {
    fn parse(input: Vec<String>) -> Self {
        let mut ret: Graph = Self::new();

        for line in input {
            let (n, e) = line.split_at(line.chars().position(|c| c == '-').unwrap());

            let value: usize = n.parse::<usize>().unwrap();
            let edges: HashSet<usize> = e[1..].split(',').map(|c| c.parse().unwrap()).collect();

            ret.entry(value)
                .and_modify(|x| x.extend(edges.iter()))
                .or_insert(edges.clone());

            for &node in &edges {
                ret.entry(node).or_default().insert(value);
            }
        }

        ret
    }

    fn bfs(&self, start: usize) -> HashMap<usize, usize> {
        let mut queue: VecDeque<usize> = VecDeque::from([start]);

        let mut dist: HashMap<usize, usize> = HashMap::new();
        dist.insert(start, 0);

        while !queue.is_empty() {
            let node: usize = queue.pop_front().unwrap();
            let d: usize = *dist.entry(node).or_default();

            for n in self.get(&node).unwrap() {
                if !dist.contains_key(n) {
                    dist.insert(*n, d + 1);
                    queue.push_back(*n);
                }
            }
        }

        dist
    }
}

fn part_one(graph: &Graph) -> usize {
    let corners: Vec<usize> = graph.iter()
        .filter(|x| x.1.iter().len() == 2)
        .map(|x| *x.0)
        .collect();

    for &n in graph.keys() {
        if graph.bfs(n).iter()
                .filter(|x| corners.contains(x.0))
                .map(|x| *x.1).collect::<Vec<usize>>()
                .windows(2).all(|w| w[0] == w[1]) {
            return n
        }
    }

    0
}

type Coords = (i64, i64);

fn local_coords(graph: &Graph) -> HashMap<usize, Coords> {
    let mut corners: Vec<usize> = graph.iter()
        .filter(|x| x.1.len() == 2)
        .map(|x| *x.0)
        .collect();
    corners.sort_unstable();

    let ca = corners[0];
    let da = graph.bfs(ca);

    let max_d = &da.values().max().unwrap_or(&0);
    let un = (*max_d / 2) + 1;
    let n_isize = un as isize;

    let cb = corners
        .iter()
        .find(|&c| *c != ca && da.get(c) == Some(&(un - 1))).unwrap();
    let db = graph.bfs(*cb);

    let mut coords: HashMap<usize, Coords> = HashMap::new();

    for (&n, &d1) in &da {
        let d2 = db[&n];
        let r = ((d1 + d2) as isize - (n_isize - 1)) / 2;
        let c = d1 as isize - r;
        coords.insert(n, (r as i64, c as i64));
    }

    coords
}

fn apply_symmetry(coords: Coords, rot: u8, flip: bool) -> Coords {
    let (mut x, mut y) = (coords.0, coords.1);

    if flip {
        std::mem::swap(&mut x, &mut y);
    }

    for _ in 0..(rot % 4) {
        let next = (y, -x);
        (x, y) = next;
    }

    (x, y)
}

fn get_coords(
    local_coords: &HashMap<usize, Coords>,
    known: &[(usize, Coords)],
    target_node: usize,
) -> Option<Coords> {
    let &(anchor_node, anchor_target) = known.first()?;
    let local_anchor = local_coords.get(&anchor_node)?;

    for flip in [false, true] {
        for rot in 0..4 {
            let anchor_rot = apply_symmetry(*local_anchor, rot, flip);
            let dr = (anchor_target.0 - anchor_rot.0) as i64;
            let dc = (anchor_target.1 - anchor_rot.1) as i64;

            let all_match = known.iter().all(|&(node, expected)| {
                if let Some(&loc) = local_coords.get(&node) {
                    let (rr, cc) = apply_symmetry(loc, rot, flip);
                    (rr + dr, cc + dc) == expected
                } else {
                    false
                }
            });

            if all_match {
                let target_loc = local_coords.get(&target_node)?;
                let (tr, tc) = apply_symmetry(*target_loc, rot, flip);
                return Some((tr + dr, tc + dc));
            }
        }
    }

    None
}

fn part_two(graph: &Graph) -> Coords {
    let coords = local_coords(graph);
    let known: Vec<(usize, Coords)> = vec![
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35)),
    ];

    if let Some(val) = get_coords(&coords, &known, 2026) {
        return val;
    }

    (0, 0)
}

pub fn run(input: Vec<String>) -> anyhow::Result<()> {
    let graph: Graph = Graph::parse(input);

    let center: usize = part_one(&graph);
    println!("PART 1: {center}");

    // Part 2
    let p = part_two(&graph);
    println!("PART 2: {:?}", p);

    Ok(())
}
