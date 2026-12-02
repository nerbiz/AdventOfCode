pub fn solve(instructions: &Vec<String>) -> i32 {
    let mut position = 50;
    let mut occurrences = 0;

    instructions.iter()
        .for_each(|instruction| {
            let parts = instruction.split_at(1);
            let direction = parts.0;
            let amount = parts.1.parse::<i32>().unwrap();

            if direction == "L" {
                position -= amount % 100;

                if position < 0 {
                    position += 100;
                }
            } else if direction == "R" {
                position += amount % 100;

                if position > 99 {
                    position -= 100;
                }
            }

            if position == 0 {
                occurrences += 1;
            }

        });

    occurrences
}
