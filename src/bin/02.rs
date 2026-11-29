advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy)]
struct KeypadPosition {
    x: u32,
    y: u32,
}

impl KeypadPosition {
    fn move_position(&mut self, instruction: char, keypad_values: &KeypadValues) {
        let max_index = keypad_values.get_square_size() - 1;
        match instruction {
            'U' => {
                if self.y > 0 && keypad_values.get_position_value(self.x, self.y - 1) != " " {
                    self.y -= 1
                }
            }
            'D' => {
                if self.y < max_index as u32
                    && keypad_values.get_position_value(self.x, self.y + 1) != " "
                {
                    self.y += 1
                }
            }
            'L' => {
                if self.x > 0 && keypad_values.get_position_value(self.x - 1, self.y) != " " {
                    self.x -= 1
                }
            }
            'R' => {
                if self.x < max_index as u32
                    && keypad_values.get_position_value(self.x + 1, self.y) != " "
                {
                    self.x += 1
                }
            }
            x => panic!("Unknown char was provided {}", x),
        }
    }

    fn do_row(&mut self, keypad_values: &KeypadValues, row: &str) {
        for instruction in row.chars() {
            self.move_position(instruction, keypad_values);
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

    fn get_square_size(&self) -> usize {
        self.values.lines().count()
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let mut output: String = String::new();
    let values = KeypadValues {
        values: "123\n456\n789\n".to_string(),
    };
    let mut keypad_position = KeypadPosition { x: 1, y: 1 };

    for row in input.lines() {
        keypad_position.do_row(&values, row);
        output.push_str(&values.get_position_value(keypad_position.x, keypad_position.y));
    }

    Some(output)
}

pub fn part_two(input: &str) -> Option<String> {
    let mut output: String = String::new();
    let values = KeypadValues {
        values: "  1  \n 234 \n56789\n ABC \n  D  \n".to_string(),
    };
    let mut keypad_position = KeypadPosition { x: 0, y: 2 };

    for row in input.lines() {
        keypad_position.do_row(&values, row);
        output.push_str(&values.get_position_value(keypad_position.x, keypad_position.y));
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_do_row_first_line_example() {
        let mut keypad_position = KeypadPosition { x: 1, y: 1 };
        let values = KeypadValues {
            values: "123\n456\n789\n".to_string(),
        };
        keypad_position.do_row(&values, "ULL");
        assert_eq!(
            values.get_position_value(keypad_position.x, keypad_position.y),
            "1"
        )
    }

    #[test]
    fn test_do_row_third_line_example() {
        let mut keypad_position = KeypadPosition { x: 2, y: 2 };
        let values = KeypadValues {
            values: "123\n456\n789\n".to_string(),
        };
        keypad_position.do_row(&values, "LURDL");
        assert_eq!(
            values.get_position_value(keypad_position.x, keypad_position.y),
            "8"
        )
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
