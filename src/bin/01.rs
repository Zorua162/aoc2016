advent_of_code::solution!(1);

#[derive(PartialEq, Debug, Clone)]
struct Location {
    x: i64,
    y: i64,
    facing: Facing,
}

impl Location {
    fn distance(&self) -> i64 {
        self.x.abs() + self.y.abs()
    }

    fn update_location(&mut self, change: Change) -> Vec<Location> {
        self.facing = change.new_facing.clone();
        let new_visited = get_new_visited(self, &change);
        new_visited
    }
}

fn get_new_visited(location: &mut Location, change: &Change) -> Vec<Location> {
    let mut new_visited: Vec<Location> = vec![];

    let old;
    let new;
    // Its only possible for one of x or y to be changed at once
    if change.delta_x != 0 {
        old = location.x;
        new = location.x + change.delta_x;
    } else {
        old = location.y;
        new = location.y + change.delta_y;
    }

    let steps = get_steps(old, new, &location.facing);
    for i in steps {
        if change.delta_x != 0 {
            location.x = i;
            dbg!(location.x);
        } else {
            location.y = i;
            dbg!(location.y);
        }

        new_visited.push(location.clone())
    }
    dbg!(location);
    new_visited
}

fn get_steps(old: i64, new: i64, facing: &Facing) -> Vec<i64> {
    use Facing::*;
    dbg!(facing);
    dbg!(old);
    dbg!(new);
    match facing {
        North => (old + 1..=new).collect(),
        East => (old + 1..=new).collect(),
        South => (new..old).rev().collect(),
        // old = 8, new = 4
        West => (new..old).rev().collect(),
    }
}

#[derive(PartialEq, Debug, Clone)]
enum Facing {
    North,
    East,
    South,
    West,
}

impl Facing {
    fn right(&self) -> Self {
        use Facing::*;
        match *self {
            North => East,
            East => South,
            South => West,
            West => North,
        }
    }

    fn left(&self) -> Self {
        use Facing::*;
        match *self {
            North => West,
            West => South,
            South => East,
            East => North,
        }
    }
}

#[derive(PartialEq, Debug)]
struct Change {
    delta_x: i64,
    delta_y: i64,
    new_facing: Facing,
}

impl Change {
    fn create(new_facing: Facing, amount: i64) -> Self {
        let mut delta_x = 0;
        let mut delta_y = 0;
        use Facing::*;
        match new_facing {
            North => delta_y += amount,
            East => delta_x += amount,
            South => delta_y -= amount,
            West => delta_x -= amount,
        };
        Change {
            delta_x,
            delta_y,
            new_facing,
        }
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    let parsed = parse_input(input);
    let mut location = Location {
        x: 0,
        y: 0,
        facing: Facing::North,
    };

    for step in parsed {
        dbg!(step);
        let change = parse_change(&location.facing, step);
        location.update_location(change);
        dbg!(&location);
    }
    Some(location.distance())
}

fn parse_input(input: &str) -> Vec<&str> {
    input.trim().split(", ").collect()
}

fn parse_change(facing: &Facing, input_move: &str) -> Change {
    let amount = parse_value(input_move);

    let new_facing = match input_move.get(..1) {
        Some("R") => facing.right(),
        Some("L") => facing.left(),
        Some(_) => panic!("Input to parse change didn't start with R or L"),
        None => panic!("Input to parse change was empty"),
    };
    Change::create(new_facing, amount)
}

fn parse_value(input_move: &str) -> i64 {
    match input_move.get(1..) {
        Some(i) => i.parse().expect("input_move wasn't a number!"),
        None => panic!("input_move didn't have a number"),
    }
}

pub fn part_two(input: &str) -> Option<i64> {
    let parsed = parse_input(input);
    let mut location = Location {
        x: 0,
        y: 0,
        facing: Facing::North,
    };

    let mut visited: Vec<Location> = vec![];

    for step in parsed {
        dbg!(step);
        let change = parse_change(&location.facing, step);
        let new_visited = location.update_location(change);

        // Check if this location is already in visited
        if let Some(cross_location) = check_already_visited(&new_visited, &visited) {
            return Some(cross_location.distance());
        }

        visited.extend(new_visited);
    }
    dbg!(visited);

    None
}

fn check_already_visited<'a>(
    new_visited: &'a Vec<Location>,
    visited: &'a Vec<Location>,
) -> Option<&'a Location> {
    // Ew double nested
    for location in new_visited {
        for visited_location in visited {
            if visited_location.x == location.x && visited_location.y == location.y {
                return Some(location);
            }
        }
    }
    return None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_ex1() {
        let result = part_one("R2, L3");
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(12));
    }

    #[test]
    fn test_parse_input() {
        let input = "one, two, three\n";
        let result = parse_input(input);
        let expected = vec!["one", "two", "three"];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_parse_change() {
        let result = parse_change(&Facing::North, "R1");
        let expected = Change {
            delta_x: 1,
            delta_y: 0,
            new_facing: Facing::East,
        };
        assert_eq!(result, expected);
    }

    #[test]
    fn test_parse_value() {
        let result = parse_value("R1");
        assert_eq!(result, 1);
    }

    #[test]
    fn test_calc_distance() {
        let location = Location {
            x: 3,
            y: 4,
            facing: Facing::North,
        };

        assert_eq!(location.distance(), 7);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two_example() {
        let result = part_two(&advent_of_code::template::read_file(
            "examples",
            DAY,
            Some("part2"),
        ));
        assert_eq!(result, Some(4));
    }
}
