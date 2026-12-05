
fn partOne(input: &str) -> u32 {
	let mut result: u32 = 0;
	for barcode in input.lines() {
		for i in 1..=barcode.len() {
			let mut substring: String = String::from(barcode.get(0..i).unwrap());
			let mut matches: bool = true;
			for j in 0..barcode.len() {
				let m: usize = j.rem_euclid(i);
				if (barcode.chars().nth(j).unwrap() != substring.chars().nth(m).unwrap() && barcode.chars().nth(j).unwrap() != '?') {
					if (substring.chars().nth(m).unwrap() == '?') {
						substring.replace_range(m..(m+1), &barcode.chars().nth(j).unwrap().to_string());
					} else {
						matches = false;
						break;
					}
				}
			}
			if (matches) {
				result += i as u32;
				break;
			}
		}
	}
	return result;
}

fn partTwo(input: &str) -> u32 {
	let mut result: u32 = 0;
	let barcode: String = input.lines().collect();
	for i in 1..=barcode.len() {
		let mut substring: String = String::from(barcode.get(0..i).unwrap());
		let mut matches: bool = true;
		for j in 0..barcode.len() {
			let m: usize = j.rem_euclid(i);
			if (barcode.chars().nth(j).unwrap() != substring.chars().nth(m).unwrap() && barcode.chars().nth(j).unwrap() != '?') {
				if (substring.chars().nth(m).unwrap() == '?') {
					substring.replace_range(m..(m+1), &barcode.chars().nth(j).unwrap().to_string());
				} else {
					matches = false;
					break;
				}
			}
		}
		if (matches) {
			result += i as u32;
			break;
		}
	}
	return result;
}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/04").trim();
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}
