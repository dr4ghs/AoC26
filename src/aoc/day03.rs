struct Map {
   width: usize,
   height: usize,
   data: Vec<bool>,
}

impl Map {
    fn new(rows: Vec<String>) -> Self {
        let width = rows.first().unwrap().len();
        let height = rows.len();
        let mut data: Vec<bool> = vec![];

        for r in rows {
            for c in r.chars() {
                data.push(c == '#');
            }
        }

        Self { 
            width,
            height,
            data,
        }
    }

    fn get(&self, pos: (usize, usize)) -> bool {
        if pos.0 >= self.width || pos.1 >= self.height {
            return false;
        }

        self.data[pos.1 * self.width + pos.0]
    }
}

fn part_one(map: &Map) -> u32 {
    let mut ret: u32 = 0;

    for size in 1..map.width {
        for x in 0..map.width-1 {
            for y in 0..map.height-1 {
                let a: (usize, usize) = (x, y);

                if !map.get(a) {
                    continue;
                }

                let b: (usize, usize) = (x + size, y);
                let c: (usize, usize) = (x, y + size);
                let d: (usize, usize) = (x + size, y + size);

                if map.get(b) && map.get(c) && map.get(d) {
                    ret += 1;
                }
            }
        }
    }

    ret
}

fn part_two(map: &Map) -> u32 {
    let mut ret: u32 = 0;

    for x in 0..map.width-1 {
        for y in 0..map.height-1 {
            let a: (usize, usize) = (x, y);

            if !map.get(a) {
                continue;
            }

            for dx in 1..map.width-x {
                for dy in 0..map.height-y {
                    let b: (usize, usize) = (x + dx, y + dy);
                    let c: (usize, usize) = (b.0 - dy, b.1 + dx);
                    let d: (usize, usize) = (c.0 - dx, c.1 - dy);

                    if map.get(b) && map.get(c) && map.get(d) {
                        ret += 1;
                    }
                }
            }
        }
    }

    ret
}

pub fn run(input: Vec<String>) -> anyhow::Result<()> {
    let map: Map = Map::new(input);

    let mut count: u32 = part_one(&map);
    println!("PART 1: {count}");

    count = part_two(&map);
    println!("PART 2: {count}");

    Ok(())
}

