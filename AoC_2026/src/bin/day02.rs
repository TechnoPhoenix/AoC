use std::collections::HashMap;

fn partOne(input: &str) -> u32 {
	let positions: HashMap<char, i32> = HashMap::from([
		('r', 0),
		('o', 1),
		('y', 2),
		('g', 3),
		('b', 4),
		('v', 5)
	]);

	let mut current: i32 = 0;
	let mut result: u32 = 0;
	for char in input.chars() {
		let goal: i32 = *positions.get(&char).unwrap();
		if (goal == current) {
			result += 6;
		} else {
			result += ((((goal - current) + 6) % 6) as u32);
			current = goal;
		}
	}
	return result;
}

fn partTwo(input: &str) -> u32 {
	let positions: HashMap<char, i32> = HashMap::from([
		('r', 0),
		('o', 1),
		('y', 2),
		('g', 3),
		('b', 4),
		('v', 5)
	]);

	let mut counter: HashMap<char, u32> = HashMap::new();
	for char in input.chars() {
		if (counter.contains_key(&char)) {
			counter.insert(char, counter.get(&char).unwrap() + 1);
		} else {
			counter.insert(char, 1);
		}
	}

	let mut result: u32 = 0;
	let mut current: char = 'r';
	while (!counter.is_empty()) {
		let mut furthest: (char, u32) = ('a', 0);
		let distance: u32;
		if(counter.contains_key(&current)) {
			furthest = (current, *counter.get(&current).unwrap());
			distance = 6;
		} else {
			for (key, value) in counter.iter() {
				if (furthest.0 == 'a') {
					furthest = (*key, *value);
				} else {
					let diff: u32 = ((((*positions.get(key).unwrap() - *positions.get(&current).unwrap()) + 6) % 6) as u32);
					let max: u32 = ((((*positions.get(&furthest.0).unwrap() - *positions.get(&current).unwrap()) + 6) % 6) as u32);
					if (diff > max) {
						furthest = (*key, *value);
					}
				}
			}
			distance = ((((*positions.get(&furthest.0).unwrap() - *positions.get(&current).unwrap()) + 6) % 6) as u32);
		}
		result += distance + ((furthest.1 - 1) * 6);
		current = furthest.0;
		counter.remove(&current);
	}
	return result;
}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/02").trim();
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}
