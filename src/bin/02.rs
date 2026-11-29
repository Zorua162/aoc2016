use std::collections::HashMap;

advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy)]
struct KeypadPosition {
    x: u32,
    y: u32,
}

impl KeypadPosition {
    fn move_position(&mut self, instruction: char) {
        match instruction {
            'U' => {
                if self.y > 0 {
                    self.y -= 1
                }
            }
            'D' => {
                if self.y < 2 {
                    self.y += 1
                }
            }
            'L' => {
                if self.x > 0 {
                    self.x -= 1
                }
            }
            'R' => {
                if self.x < 2 {
                    self.x += 1
                }
            }
            x => panic!("Unknown char was provided {}", x),
        }
    }

    fn get_value(&self) -> &str {
        let row_one: HashMap<u32, &str> = HashMap::from([(0, "1"), (1, "2"), (2, "3")]);
        let row_two: HashMap<u32, &str> = HashMap::from([(0, "4"), (1, "5"), (2, "6")]);
        let row_three: HashMap<u32, &str> = HashMap::from([(0, "7"), (1, "8"), (2, "9")]);

        let key_map: HashMap<u32, HashMap<u32, &str>> =
            HashMap::from([(0, row_one), (1, row_two), (2, row_three)]);

        let row = key_map.get(&self.y);

        let out_option = match row {
            Some(map) => map.get(&self.x),
            None => panic!("Could not find row map location"),
        };

        match out_option {
            Some(out) => out,
            None => panic!("Out was not found"),
        }
    }

    fn do_row(&mut self, row: &str) {
        for instruction in row.chars() {
            self.move_position(instruction);
        }
    }

    fn move_position_part2(&mut self, instruction: char, keypad_values: &KeypadValues) {
        match instruction {
            'U' => {
                if self.y > 0 && keypad_values.get_position_value(self.x, self.y - 1) != " " {
                    self.y -= 1
                }
            }
            'D' => {
                if self.y < 4 && keypad_values.get_position_value(self.x, self.y + 1) != " " {
                    self.y += 1
                }
            }
            'L' => {
                if self.x > 0 && keypad_values.get_position_value(self.x - 1, self.y) != " " {
                    self.x -= 1
                }
            }
            'R' => {
                if self.x < 4 && keypad_values.get_position_value(self.x + 1, self.y) != " " {
                    self.x += 1
                }
            }
            x => panic!("Unknown char was provided {}", x),
        }
    }

    fn do_part2_row(&mut self, keypad_values: &KeypadValues, row: &str) {
        for instruction in row.chars() {
            self.move_position_part2(instruction, keypad_values);
        }
    }
}

struct KeypadValues {
    values: String,
}
impl KeypadValues {
    fn get_position_value(&self, x: u32, y: u32) -> String {
        let lines: Vec<&str> = self.values.lines().collect();
        let raw_row = lines.get(y as usize);

        let row = match raw_row {
            Some(i) => i,
            None => panic!("Unknown row in keypad values {}", y),
        };

        let row_list = row.chars().collect::<Vec<char>>();

        let raw_char = row_list.get(x as usize);

        let char = match raw_char {
            Some(i) => i,
            None => panic!("Unknown char position in keypad values {}", x),
        };

        char.to_string()
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let mut keypad_position = KeypadPosition { x: 1, y: 1 };
    let mut output: String = String::new();

    for row in input.lines() {
        keypad_position.do_row(row);
        output.push_str(keypad_position.get_value());
    }

    Some(output)
}

pub fn part_two(input: &str) -> Option<String> {
    let mut output: String = String::new();
    let raw_values = "  1  \n 234 \n56789\n ABC \n  D  \n";

    let values = KeypadValues {
        values: raw_values.to_string(),
    };

    let mut keypad_position = KeypadPosition { x: 0, y: 2 };

    for row in input.lines() {
        keypad_position.do_part2_row(&values, row);
        let out_value = values.get_position_value(keypad_position.x, keypad_position.y);
        output.push_str(&out_value);
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_do_row_first_line_example() {
        let mut keypad_position = KeypadPosition { x: 1, y: 1 };
        keypad_position.do_row("ULL");
        assert_eq!(keypad_position.get_value(), "1")
    }

    #[test]
    fn test_do_row_third_line_example() {
        let mut keypad_position = KeypadPosition { x: 2, y: 2 };
        keypad_position.do_row("LURDL");
        assert_eq!(keypad_position.get_value(), "8")
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(String::from("1985")));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY, None));
        assert_eq!(result, Some(String::from("5DB3")));
    }
}
