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
	// solution is based on: https://www.reddit.com/r/adventofcode/s/5ZxchYKoBe
	
	let mut equations_x: Vec<HashMap<String, f64>> = Vec::new();
	let mut equations_y: Vec<HashMap<String, f64>> = Vec::new();
	for line in input.lines() {
		let parts: Vec<&str> = line.split(" ").collect();
		let location = String::from(parts[0]);
		if (line.contains("is at")) {
			let coords: Vec<f64> = parts[3].split(",").map(|x| x.parse::<f64>().unwrap()).collect();
			let mut equation_x: HashMap<String, f64> = HashMap::new();
			let mut equation_y: HashMap<String, f64> = HashMap::new();
			equation_x.insert(location.clone(), 1.0);
			equation_y.insert(location.clone(), 1.0);
			equation_x.insert(String::from("CONSTANT"), coords[0]);
			equation_y.insert(String::from("CONSTANT"), coords[1]);
			equations_x.push(equation_x);
			equations_y.push(equation_y);
		} else if (line.contains("is between")) {
			let loc_A = String::from(parts[3]);
			let loc_B = String::from(parts[5]);
			let mut equation_x: HashMap<String, f64> = HashMap::new();
			let mut equation_y: HashMap<String, f64> = HashMap::new();
			equation_x.insert(String::from("CONSTANT"), 0.0);
			equation_y.insert(String::from("CONSTANT"), 0.0);
			equation_x.insert(location.clone(), 2.0);
			equation_y.insert(location.clone(), 2.0);
			equation_x.insert(loc_A.clone(), -1.0);
			equation_y.insert(loc_A.clone(), -1.0);
			equation_x.insert(loc_B.clone(), -1.0);
			equation_y.insert(loc_B.clone(), -1.0);
			equations_x.push(equation_x);
			equations_y.push(equation_y);
		} else if (line.contains("from")) {
			let coords: Vec<f64> = parts[2].split(",").map(|x| x.parse::<f64>().unwrap()).collect();
			//println!("Parsed: {}\nInto: {:?}", parts[2], coords);
			let loc_A = String::from(parts[4]);
			let mut equation_x: HashMap<String, f64> = HashMap::new();
			let mut equation_y: HashMap<String, f64> = HashMap::new();
			equation_x.insert(location.clone(), 1.0);
			equation_y.insert(location.clone(), 1.0);
			equation_x.insert(String::from("CONSTANT"), coords[0]);
			equation_y.insert(String::from("CONSTANT"), coords[1]);
			//println!("1_EQ: {:?}", equation_x);
			//println!("2_EQ: {:?}", equation_y);
			equation_x.insert(loc_A.clone(), -1.0);
			equation_y.insert(loc_A.clone(), -1.0);
			equations_x.push(equation_x);
			equations_y.push(equation_y);
		} else {
			println!("Unable to parse line:\n{line}");
		}
	}
		
	solver(&mut equations_x);
	solver(&mut equations_y);
	
	let coord_X = equations_x.iter().find(|x| (x.contains_key("X"))).unwrap().get("CONSTANT").unwrap();
	let coord_Y = equations_y.iter().find(|x| (x.contains_key("X"))).unwrap().get("CONSTANT").unwrap();
	
	let result: String = format!("{},{}", coord_X, coord_Y);
	
	return result;
}

fn solver(equations: &mut Vec<HashMap<String, f64>>) {
	for i in 0..equations.len() {
		let pivot_entry = equations[i].iter().find(|(key, value)| (**key != String::from("CONSTANT") && **value != 0.0));
		let pivot: String;
		let mut coefficient: f64;
		match pivot_entry {
			Some((key, value)) => {
				pivot = key.clone();
				coefficient = *value;
			},
			None => {continue;}
		}
		
		for value in equations[i].values_mut() {
			*value /= coefficient;
		}
		
		for j in 0..equations.len() {
			if (i != j && equations[j].contains_key(&pivot)) {
				coefficient = *equations[j].get(&pivot).unwrap();
				
				let keys: Vec<String> = equations[i].keys().cloned().collect();
				for key in keys {
					if(!equations[j].contains_key(&key)) {
						equations[j].insert(key.clone(), 0.0);
					}
					let source = *equations[i].get(&key).unwrap();
					let val = equations[j].get_mut(&key).unwrap();
					*val -= source * coefficient;
				}
			}
		}
	}
}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/07").trim();
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}
