use std::collections::HashMap;

struct Location {
	operation: String,
	operands: Vec<String>
}

fn partOne(input: &str) -> String {
	let mut locations: HashMap<String, Location> = HashMap::new();
	for line in input.lines() {
		let parts: Vec<&str> = line.split(" ").collect();
		let loc = String::from(parts[0]);
		if (line.contains("is at")) {
			let coords: Vec<String> = parts[3].split(",").map(|x| String::from(x)).collect();
			let location: Location = Location {operation: String::from("Location"), operands: coords};
			locations.insert(loc, location);
		} else if (line.contains("is between")) {
			let coords: Vec<String> = vec![String::from(parts[3]), String::from(parts[5])];
			let location: Location = Location {operation: String::from("Between"), operands: coords};
			locations.insert(loc, location);
		} else if (line.contains("from")) {
			let mut coords: Vec<String> = parts[2].split(",").map(|x| String::from(x)).collect();
			coords.push(String::from(parts[4]));
			let location: Location = Location {operation: String::from("Offset"), operands: coords};
			locations.insert(loc, location);
		} else {
			println!("Unable to parse line:\n{line}");
		}
	}
	
	let result: String = find_location(&String::from("SHOVEL"), &locations);
	
	return result;
}

fn find_location(loc: &String, locations: &HashMap<String, Location>) -> String {
	let result: String;
	let location = locations.get(loc).unwrap();
	match  location.operation.as_str() {
		"Location" => {
			result = format!("{},{}", location.operands[0], location.operands[1]);
		},
		"Between" => {
			let coords_A: Vec<i32> = find_location(&location.operands[0], locations).split(",").map(|x| x.parse().unwrap()).collect();
			let coords_B: Vec<i32> = find_location(&location.operands[1], locations).split(",").map(|x| x.parse().unwrap()).collect();
			let coord_X: i32 = (coords_A[0] + coords_B[0]) / 2;
			let coord_Y: i32 = (coords_A[1] + coords_B[1]) / 2;
			result = format!("{},{}", coord_X, coord_Y);
		},
		"Offset" => {
			let coords_A: Vec<i32> = find_location(&location.operands[2], locations).split(",").map(|x| x.parse().unwrap()).collect();
			let coord_X = coords_A[0] + location.operands[0].parse::<i32>().unwrap();
			let coord_Y = coords_A[1] + location.operands[1].parse::<i32>().unwrap();
			result = format!("{},{}", coord_X, coord_Y);
		},
		_ => {
			println!("Invalid operation");
			result = String::from("");
		}
	}
	return result;
}

fn partTwo(input: &str) -> String {	
	return String::from("result");
}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/07").trim();
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}
