use std::io::BufRead;

struct Map {
   width: usize,
   height: usize,
   data: Vec<bool>,
}

impl Map {
    fn new(width: usize, height: usize, rows: Vec<String>) -> Self {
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

struct Region {
    x: usize,
    y: usize,
    size: usize,
}

impl Region {
    fn check(&self, map: &Map) -> usize {
        let a: (usize, usize) = (self.x, self.y);
        let b: (usize, usize) = (self.x + self.size, self.y);
        let c: (usize, usize) = (self.x, self.y + self.size);
        let d: (usize, usize) = (self.x + self.size, self.y + self.size);

        let mut ret: usize = 0;

        if map.get(a) && map.get(b) && map.get(c) && map.get(d) {
            ret += 1;
        }

        ret
    }

    fn march(&mut self, map: &Map) -> usize {
       let mut res: usize = 0;

       if self.y + self.size >= map.height {
           return res;
       }

       res += self.check(map);

       self.x += 1;
       if self.x + self.size >= map.width {
           self.x = 0;
           self.y += 1;
       }

       res + self.march(map)
    }
}

fn main() -> anyhow::Result<()> {
    let mut rows: Vec<String> = vec![];

    let mut height: usize = 0;
    for maybe_line in std::io::BufReader::new(std::fs::File::open("./res/input.txt")?).lines() {
        let line = maybe_line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        rows.push(line.to_string());
        height += 1;
    }
    let width = rows[0].len();

    let map: Map = Map::new(width, height, rows);

    let mut count: usize = 0;
    for size in 1..map.width {
        let mut region: Region = Region {
            x: 0,
            y: 0,
            size,
        };

        count += region.march(&map);
    }

    println!("{count}");

    // A . . . B
    // . . . . .
    // . . . . .
    // . . . . .
    // D . . . C

    count = 0;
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
                        count += 1;
                    }
                }
            }
        }
    }

    println!("{count}");

    Ok(())
}
