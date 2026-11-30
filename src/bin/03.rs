advent_of_code::solution!(3);

fn check_valid_triangle(line: &str) -> bool {
    let filtered: Vec<u32> = line
        .split(" ")
        .filter(|x| !x.is_empty())
        .map(|x| x.parse().expect("Expected a number here"))
        .collect();
    dbg!(&filtered);
    filtered[0] + filtered[1] > filtered[2]
        && filtered[1] + filtered[2] > filtered[0]
        && filtered[2] + filtered[0] > filtered[1]
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut count = 0;
    for line in input.lines() {
        if check_valid_triangle(line) {
            count += 1;
        }
    }
    Some(count)
}
// 1583 -- too high

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_example() {
        let input = "5  10  25";
        let result = part_one(input);
        assert_eq!(result, Some(0));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, None);
    }
}
