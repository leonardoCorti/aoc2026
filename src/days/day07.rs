#![allow(dead_code)]
use log::debug;

#[derive(Debug)]
enum Dependency {
    From {
        id: String,
        delta_x: isize,
        delta_y: isize,
    },
    Betweeen {
        id1: String,
        id2: String,
    },
}

#[derive(Debug)]
struct Location {
    id: String,
    x: Option<isize>,
    y: Option<isize>,
    depends: Option<Dependency>,
}

impl Location {
    pub fn parse(input: &str) -> Self {
        let (id, description) = input.split_once(" is ").expect("invalid location fromat");
        let id = id.trim().to_string();
        match description {
            s if s.starts_with("at ") => {
                // debug!("{s} is at");
                let (x, y) = s.strip_prefix("at ").unwrap().split_once(",").unwrap();
                Self {
                    id,
                    x: Some(x.trim().parse().unwrap()),
                    y: Some(y.trim().parse().unwrap()),
                    depends: None,
                }
            }
            s if s.contains("from") => {
                // debug!("{s} from");
                let (coords, reference) = s.split_once(" from ").unwrap();
                let (dx, dy) = coords.split_once(",").unwrap();
                Self {
                    id,
                    x: None,
                    y: None,
                    depends: Some(Dependency::From {
                        id: reference.trim().to_string(),
                        delta_x: dx.trim().parse().unwrap(),
                        delta_y: dy.trim().parse().unwrap(),
                    }),
                }
            }
            s if s.starts_with("between ") => {
                // debug!("{s} is between");
                let (id1, id2) = s
                    .strip_prefix("between ")
                    .unwrap()
                    .split_once(" and ")
                    .unwrap();

                Self {
                    id,
                    x: None,
                    y: None,
                    depends: Some(Dependency::Betweeen {
                        id1: id1.to_owned(),
                        id2: id2.to_owned(),
                    }),
                }
            }
            _ => panic!("should not find this kind of line"),
        }
    }

    /// first version that does not update x and y
    pub fn calculate(&self, locations: &Vec<Location>) -> (isize, isize) {
        debug!("calculating {self:?}");
        if let (Some(x), Some(y)) = (self.x, self.y) {
            return (x, y);
        }
        if let Some(dep) = &self.depends {
            match dep {
                Dependency::From {
                    id,
                    delta_x,
                    delta_y,
                } => {
                    let dep = locations.iter().find(|l| l.id == *id).unwrap();
                    let (depx, depy) = dep.calculate(locations);
                    return (delta_x + depx, delta_y + depy);
                }
                Dependency::Betweeen { id1, id2 } => {
                    let dep1 = locations
                        .iter()
                        .find(|l| l.id == *id1)
                        .unwrap()
                        .calculate(locations);
                    let dep2 = locations
                        .iter()
                        .find(|l| l.id == *id2)
                        .unwrap()
                        .calculate(locations);

                    return (dep1.0.midpoint(dep2.0), dep1.1.midpoint(dep2.1));
                }
            }
        }
        todo!()
    }
}

fn calculate(locations: &mut [Location], index: usize) -> (isize, isize) {
    if let (Some(x), Some(y)) = (locations[index].x, locations[index].y) {
        return (x, y);
    }

    let dep = match locations[index].depends.as_ref().unwrap() {
        Dependency::From {
            id,
            delta_x,
            delta_y,
        } => Dependency::From {
            id: id.clone(),
            delta_x: *delta_x,
            delta_y: *delta_y,
        },
        Dependency::Betweeen { id1, id2 } => Dependency::Betweeen {
            id1: id1.clone(),
            id2: id2.clone(),
        },
    };

    let (x, y) = match dep {
        Dependency::From {
            id,
            delta_x,
            delta_y,
        } => {
            let i = locations.iter().position(|l| l.id == id).unwrap();
            let (x, y) = calculate(locations, i);
            (x + delta_x, y + delta_y)
        }
        Dependency::Betweeen { id1, id2 } => {
            let i1 = locations.iter().position(|l| l.id == id1).unwrap();
            let (x1, y1) = calculate(locations, i1);

            let i2 = locations.iter().position(|l| l.id == id2).unwrap();
            let (x2, y2) = calculate(locations, i2);

            (x1.midpoint(x2), y1.midpoint(y2))
        }
    };

    locations[index].x = Some(x);
    locations[index].y = Some(y);

    (x, y)
}
pub fn part1(input: &str) -> String {
    debug!("debug in part1");
    let mut locations: Vec<Location> = input.lines().map(Location::parse).collect();
    debug!("{locations:?}");
    // let shovel = locations
    //     .iter()
    //     .find(|l| l.id == "SHOVEL")
    //     .expect("could not find shovel");
    // debug!("{shovel:?}");
    // let (x, y) = shovel.calculate(&locations);
    // format!("{x},{y}")
    let shovel_index = locations
        .iter()
        .position(|l| l.id == "SHOVEL")
        .expect("could not find shovel");
    let (x, y) = calculate(&mut locations, shovel_index);
    debug!("{locations:?}");
    format!("{x},{y}")
}

pub fn part2(input: &str) -> String {
    debug!("debug in part1");
    let locations: Vec<Location> = input.lines().map(Location::parse).collect();
    debug!("{locations:?}");
    0.to_string()
}

crate::generate_tests!(
    r#"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#,
    "10185,13797",
    "17"
);
