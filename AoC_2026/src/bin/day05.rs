use std::collections::HashSet;

struct Operation {
	operation: String,
	operands: Vec<u32>
}

fn partOne(input: &str) -> u32 {
	let mut buttons: Vec<Operation> = Vec::new();
	for button in input.split(" ") {
		if (button.contains("bksp")) {
			let op = Operation {
				operation: String::from("bksp"),
				operands: Vec::new()
			};
			buttons.push(op);
		} else if (button.contains("oct")) {
			let op = Operation {
				operation: String::from("oct"),
				operands: Vec::new()
			};
			buttons.push(op);
		} else if (button.contains("->")) {
			let mut op = Operation {
				operation: String::from("replace"),
				operands: Vec::new()
			};
			for operand in button.trim_matches(['[', ']']).split("->") {
				op.operands.push(operand.parse().unwrap());
			}
			buttons.push(op);
		} else if (button.contains("/")) {
			let mut op = Operation {
				operation: String::from("divide"),
				operands: Vec::new()
			};
			op.operands.push(button.trim_matches(['[', ']', '/']).parse().unwrap());
			buttons.push(op);
		} else if (button.contains("*")) {
			let mut op = Operation {
				operation: String::from("multiply"),
				operands: Vec::new()
			};
			op.operands.push(button.trim_matches(['[', ']', '*']).parse().unwrap());
			buttons.push(op);
		} else {
			let mut op = Operation {
				operation: String::from("append"),
				operands: Vec::new()
			};
			op.operands.push(button.trim_matches(['[', ']']).parse().unwrap());
			buttons.push(op);
		}
	}
	
	let mut numbers: HashSet<u32> = HashSet::new();
	numbers.insert(0);
	
	for _i in 0..3 {
		let mut new_numbers: HashSet<u32> = HashSet::new();
		for number in numbers.iter() {
			for button in buttons.iter() {
				new_numbers.insert(applyOperation(number, button));
			}
		}
		numbers.extend(new_numbers);
	}
	
	let mut result: u32 = 0;
	for number in numbers {
		result += number;
	}
	
	return result;
}

fn partTwo(input: &str) -> u32 {
	let mut buttons: Vec<Operation> = Vec::new();
	for button in input.split(" ") {
		if (button.contains("bksp")) {
			let op = Operation {
				operation: String::from("bksp"),
				operands: Vec::new()
			};
			buttons.push(op);
		} else if (button.contains("oct")) {
			let op = Operation {
				operation: String::from("oct"),
				operands: Vec::new()
			};
			buttons.push(op);
		} else if (button.contains("->")) {
			let mut op = Operation {
				operation: String::from("replace"),
				operands: Vec::new()
			};
			for operand in button.trim_matches(['[', ']']).split("->") {
				op.operands.push(operand.parse().unwrap());
			}
			buttons.push(op);
		} else if (button.contains("/")) {
			let mut op = Operation {
				operation: String::from("divide"),
				operands: Vec::new()
			};
			op.operands.push(button.trim_matches(['[', ']', '/']).parse().unwrap());
			buttons.push(op);
		} else if (button.contains("*")) {
			let mut op = Operation {
				operation: String::from("multiply"),
				operands: Vec::new()
			};
			op.operands.push(button.trim_matches(['[', ']', '*']).parse().unwrap());
			buttons.push(op);
		} else {
			let mut op = Operation {
				operation: String::from("append"),
				operands: Vec::new()
			};
			op.operands.push(button.trim_matches(['[', ']']).parse().unwrap());
			buttons.push(op);
		}
	}
	
	let mut numbers: HashSet<u32> = HashSet::new();
	numbers.insert(0);
	let mut last_length: u32 = 0;
	
	while(numbers.len() as u32 != last_length) {
		let mut new_numbers: HashSet<u32> = HashSet::new();
		for number in numbers.iter() {
			for button in buttons.iter() {
				let new_number: u32 = applyOperation(number, button);
				if (new_number <= 9999) {
					new_numbers.insert(new_number);
				}
			}
		}
		last_length = numbers.len() as u32;
		numbers.extend(new_numbers);
	}
	
	let mut result: u32 = 0;
	for number in numbers {
		result += number;
	}
	
	return result;
}

fn applyOperation(number: &u32, button: &Operation) -> u32 {
	match button.operation.as_str(){
		"bksp" => {return number/10},
		"oct" => {return format!("{:o}", number).parse().unwrap()},
		"replace" => {return number.to_string().replace(&button.operands[0].to_string(), &button.operands[1].to_string()).parse().unwrap()},
		"divide" => {return number/button.operands[0]},
		"multiply" => {return number*button.operands[0]},
		"append" => {return (number*10)+button.operands[0]},
		_ => {println!("unkown operation"); return 0;}
	}
}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/05").trim();
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}
