pub fn solve(instructions: &Vec<String>) -> i32 {
    let mut position = 50;
    let mut zero_crossings = 0;

    instructions.iter()
        .for_each(|instruction| {
            let parts = instruction.split_at(1);
            let direction = parts.0;
            let mut amount = parts.1.parse::<i32>().unwrap();

            // Ensures max 1 add per cycle
            let mut add_crossing = false;

            // Skip if already at zero (don't count twice)
            let skip_adding = position == 0;

            zero_crossings += amount / 100;
            amount %= 100;

            if direction == "L" {
                position -= amount;

                if position < 0 {
                    position += 100;
                    add_crossing = true;
                }
            } else if direction == "R" {
                position += amount;

                if position > 99 {
                    position -= 100;
                    add_crossing = true;
                }
            }

            if position == 0 {
                add_crossing = true;
            }

            if ! skip_adding && add_crossing {
                zero_crossings += 1;
            }
        });

    zero_crossings
}
