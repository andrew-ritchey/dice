use std::io;
use rand::Rng;

// 1. Define the Dice Type Enum
enum Dice {
    D4,
    D6,
    D8,
    D10,
    D12,
    D20,
    D100,
}

impl Dice {
    fn roll(&self) -> u32 {
        let mut rng = rand::thread_rng(); // Get a random number generator
        match self {
            Dice::D4 => rng.gen_range(1..=4), // Roll 1 to 4 (inclusive)
            Dice::D6 => rng.gen_range(1..=6), // Roll 1 to 6
            Dice::D8 => rng.gen_range(1..=8),
            Dice::D10 => rng.gen_range(1..=10),
            Dice::D12 => rng.gen_range(1..=12),
            Dice::D20 => rng.gen_range(1..=20),
            Dice::D100 => rng.gen_range(1..=100),
        }
    }
}

fn roll_dice(d: &Vec<&str>) {
    let num_dice: u32 = d[0].trim().parse().expect("Invalid number of dice");
    let sides: u32 = d[1].trim().parse().expect("Invalid number of sides");

    let mut total = 0;
    for _ in 0..num_dice {
	let result = 
            match sides {
                4 => Dice::D4.roll(),
                6 => Dice::D6.roll(),
                8 => Dice::D8.roll(),
                10 => Dice::D10.roll(),
                12 => Dice::D12.roll(),
                20 => Dice::D20.roll(),
                100 => Dice::D100.roll(),
                _other => 0,
            };
        total += result;
    }
    println!("Rolled {}d{} for a total of: {}\n\n", num_dice, sides, total);
}

fn main() {
    loop {
    	println!("Enter dice to roll:");
        let mut dice = String::new();
        io::stdin()
            .read_line(&mut dice)
            .expect("Failed to read dice");
        
        dice = dice.to_lowercase();
	let parts: Vec<&str> = dice.split('d').collect();
        roll_dice(&parts);
    }
}
