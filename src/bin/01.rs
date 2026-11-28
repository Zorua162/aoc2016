advent_of_code::solution!(1);

#[derive(PartialEq, Debug)]
struct Location {
    x: i64,
    y: i64,
    facing: Facing,
}

impl Location {
    fn distance(&self) -> i64 {
        self.x.abs() + self.y.abs()
    }
}

#[derive(PartialEq, Debug)]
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
    print!("{}", input);
    let parsed = parse_input(input);
    let mut location = Location {
        x: 0,
        y: 0,
        facing: Facing::North,
    };

    for step in parsed {
        let change = parse_change(&location.facing, step);
        location = update_location(location, change)
    }
    dbg!(&location);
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

fn update_location(mut location: Location, change: Change) -> Location {
    location.x += change.delta_x;
    location.y += change.delta_y;
    location.facing = change.new_facing;
    location
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_ex1() {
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
