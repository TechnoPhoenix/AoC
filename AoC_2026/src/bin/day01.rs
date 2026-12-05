use std::collections::HashMap;

fn partOne(input: &str) -> u32 {
	let mut counter: HashMap<u32, u32> = HashMap::new();
	for line in input.lines() {
		let num: u32 = line.trim().parse().unwrap();
		if (counter.contains_key(&num)) {
			counter.insert(num, counter.get(&num).unwrap() + 1);
		} else {
			counter.insert(num, 1);
		}
	}
	let mut result: u32 = 1;
	for _i in 0..3 {
		let mut max: (u32, u32) = (0, 0);
		for (key, value) in counter.iter() {
			if (*value > max.1) {
				max = (*key, *value);
			}
		}
		result *= max.0;
		counter.remove(&max.0);
	}
	return result;
}

fn partTwo(input: &str) -> u32 {
	let mut counter: HashMap<u32, u32> = HashMap::new();
	for line in input.lines() {
		let num: u32 = line.trim().parse().unwrap();
		if (counter.contains_key(&num)) {
			counter.insert(num, counter.get(&num).unwrap() + 1);
		} else {
			counter.insert(num, 1);
		}
	}
	let mut result: u32 = 1;
	for _i in 0..3 {
		let mut min: (u32, u32) = (0, u32::MAX);
		for (key, value) in counter.iter() {
			if (*value < min.1) {
				min = (*key, *value);
			}
		}
		result *= min.0;
		counter.remove(&min.0);
	}
	return result;

}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/01");
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}
