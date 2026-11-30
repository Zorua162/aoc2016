advent_of_code::solution!(3);

fn check_valid_triangle(line: &str) -> bool {
    let filtered: Vec<u32> = line
        .split(" ")
        .filter(|x| !x.is_empty())
        .map(|x| x.parse().expect("Expected a number here"))
        .collect();
    dbg!(&filtered);
    if filtered.len() != 3 {
        return false;
    };
    check_side_sums(filtered)
}

fn check_side_sums(sides: Vec<u32>) -> bool {
    sides[0] + sides[1] > sides[2]
        && sides[1] + sides[2] > sides[0]
        && sides[2] + sides[0] > sides[1]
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

pub fn part_two(input: &str) -> Option<u64> {
    let lines = input.lines().collect::<Vec<&str>>();
    let chunks: Vec<&[&str]> = lines.chunks(3).collect();

    let mut count: u64 = 0;

    for chunk in chunks {
        count += count_valid_in_chunk(chunk)
    }

    Some(count)
}

fn count_valid_in_chunk(chunk: &[&str]) -> u64 {
    let mut parsed: Vec<Vec<&str>> = vec![];

    for line in chunk {
        parsed.push(line.split(" ").filter(|x| !x.is_empty()).collect())
    }

    let transposed = transpose(parsed);

    let mut count = 0;

    for sides in transposed {
        let parsed = sides
            .iter()
            .map(|x| x.parse().expect("Expected a number here"))
            .collect();
        if check_side_sums(parsed) {
            count += 1;
        }
    }

    count
}

fn transpose(chunk: Vec<Vec<&str>>) -> Vec<Vec<&str>> {
    let mut out: Vec<Vec<&str>> = vec![vec!["", "", ""], vec!["", "", ""], vec!["", "", ""]];

    for (i, line) in chunk.iter().enumerate() {
        for (j, item) in line.iter().enumerate() {
            out[j][i] = item
        }
    }
    out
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
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(8));
    }

    #[test]
    fn test_transpose() {
        let input = [
            ["55", "656", "94"].to_vec(),
            ["612", "375", "90"].to_vec(),
            ["663", "550", "179"].to_vec(),
        ]
        .to_vec();
        let expected = [
            ["55", "612", "663"].to_vec(),
            ["656", "375", "550"].to_vec(),
            ["94", "90", "179"].to_vec(),
        ]
        .to_vec();

        let result = transpose(input);

        assert_eq!(result, expected);
    }
}
