
fn partOne(input: &str) -> String {
	let mut seed: String = String::from("");
	let mut start: usize = 0;
	let mut length: usize = 0;
	
	for line in input.lines() {
		let parts: Vec<&str> = line.split(":").collect();
		match parts[0] {
			"Seed" => {
				seed = String::from(parts[1].trim());
			},
			"Password start" => {
				start = parts[1].trim().parse().unwrap();
			},
			"Password length" => {
				length = parts[1].trim().parse().unwrap();
			},
			_ => {panic!();}
		}
	}
	
	let mut password: Vec<char> = seed.chars().collect();
	let mut counter: usize = 0;
	
	while (password.len() < (start + length)) {
		counter += 1;
		for i in 0..counter {
			let index = ((counter - 1) * 2) - i;
			password.push(password[index]);
		}
	}
	
	
	let result: String = password.get((start - 1)..(start + length - 1)).unwrap().iter().collect();
	
	return result;	
}

fn partTwo(input: &str) -> String {
	let mut seed: Vec<char> = Vec::new();
	let mut start: usize = 0;
	let mut length: usize = 0;
	
	for line in input.lines() {
		let parts: Vec<&str> = line.split(":").collect();
		match parts[0] {
			"Seed" => {
				seed = parts[1].trim().chars().collect();
			},
			"Password start" => {
				start = parts[1].trim().parse().unwrap();
			},
			"Password length" => {
				length = parts[1].trim().parse().unwrap();
			},
			_ => {panic!();}
		}
	}
	
	start += 100000000000000;
	
	let mut password: Vec<char> = Vec::new();
	
	for i in 0..length {
		let mut index = start + i;
		while (index > seed.len()) {
			let iteration: u32 = ((-0.5 + (0.25 + (2.0 * (index - seed.len() - 1) as f64)).sqrt()) as u32) + 1;
			let diff: u32 = (((iteration * iteration) + iteration) / 2) - ((index - seed.len()) as u32);
			index = (iteration + diff) as usize;
		}
		password.push(*seed.get(index - 1).unwrap());
	}
	
	let result = password.iter().collect();
	
	return result;
}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/08").trim();
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}