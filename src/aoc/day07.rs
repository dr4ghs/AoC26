use std::collections::{HashMap, VecDeque};

use regex::Regex;

type Point = (i64, i64);

enum Token {
    Coords(Point),
    From(Point, String),
    Between(String, String),
}

type Instructions = HashMap<String, Token>;

trait Exec {
    fn parse(input: Vec<String>) -> Self;
    fn find(&self, name: &str) -> Point;
}

impl Exec for Instructions {
    fn parse(input: Vec<String>) -> Self {
        let mut ret: Instructions = Instructions::new();

        let coords_re: Regex = Regex::new(r"([A-Z]+) is at ([0-9]+,[0-9]+)").unwrap();
        let from_re: Regex =
            Regex::new(r"([A-Z]+) is ([\+|\-][0-9]+,[\+|\-][0-9]+) from ([A-Z]+)").unwrap();
        let between_re: Regex = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();

        for inst in input {
            if let Some((_, [name, point])) = coords_re
                .captures_iter(&inst.to_string())
                .map(|i| i.extract())
                .next()
                && let Some((x, y)) = point.split_once(",")
            {
                let p = (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap());
                ret.entry(name.to_string()).or_insert(Token::Coords(p));
            }

            if let Some((_, [name, point, other])) = from_re
                .captures_iter(&inst.to_string())
                .map(|i| i.extract())
                .next()
                && let Some((x, y)) = point.split_once(",")
            {
                let p = (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap());
                ret.entry(name.to_string())
                    .or_insert(Token::From(p, other.to_string()));
            }

            if let Some((_, [name, p1, p2])) = between_re
                .captures_iter(&inst.to_string())
                .map(|i| i.extract())
                .next()
            {
                ret.entry(name.to_string())
                    .or_insert(Token::Between(p1.to_string(), p2.to_string()));
            }
        }

        ret
    }

    fn find(&self, name: &str) -> Point {
        let mut stack = Vec::from([self.get(name).unwrap()]);
        let mut points: VecDeque<Point> = VecDeque::new();

        while let Some(token) = stack.pop() {
            match &token {
                Token::Coords(point) => points.push_front(*point),
                Token::Between(n1, n2) => 'between: {
                    let t1 = self.get(n1).unwrap();
                    if !matches!(t1, Token::Coords(_)) {
                        stack.push(t1);
                        break 'between;
                    }

                    let t2 = self.get(n2).unwrap();
                    if !matches!(t2, Token::Coords(_)) {
                        stack.push(t2);
                        break 'between;
                    }

                    let p1 = points.pop_front().unwrap();
                    let p2 = points.pop_front().unwrap();

                    points.push_front(((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2));
                }
                Token::From(point, name) => 'from: {
                    points.push_front(*point);

                    let t = self.get(name).unwrap();
                    if !matches!(t, Token::Coords(_)) {
                        stack.push(t);
                        break 'from;
                    }

                    let p = points.pop_front().unwrap();
                    points.push_front((p.0 + point.0, p.1 + point.1));
                }
            }
        }

        println!("{}", points.len());
        points.pop_front().unwrap()
    }
}

fn part_one(instructions: &Instructions) -> Point {
    instructions.find("SHOVEL")
}

pub fn run(input: Vec<String>) -> anyhow::Result<()> {
    let instructions: Instructions = Instructions::parse(input);

    let shovel = part_one(&instructions);
    println!("PART 1: {:?}", shovel);

    Ok(())
}
