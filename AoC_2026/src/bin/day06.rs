use std::collections::HashMap;
use std::collections::HashSet;

fn partOne(input: &str) -> u32 {
	let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();
	let mut lights: HashSet<u32> = HashSet::new();
	
	for line in input.lines() {
		let parts: Vec<&str> = line.split("-").collect();
		let light_id: u32 = parts[0].parse().unwrap();
		let other_ids: Vec<u32> = parts[1].split(",").map(|x| x.parse().unwrap()).collect();
		lights.insert(light_id);
		if (connections.contains_key(&light_id)) {
			connections.get_mut(&light_id).unwrap().extend(other_ids.clone());
		} else {
			connections.insert(light_id, other_ids.clone());
		}
		for id in other_ids.iter() {
			if (connections.contains_key(id)) {
				connections.get_mut(id).unwrap().push(light_id);
			} else {
				connections.insert(*id, Vec::from([light_id]));
			}
		}
	}
	
	let mut corners: Vec<u32> = Vec::new();
	for (key, value) in connections.iter() {
		if (value.len() == 2) {
			corners.push(*key);
		}
	}
	
	let mut depth: u32 = 0;
	let lights_copy: HashSet<u32> = lights.clone();
	while (lights.len() > 1) {
		depth += 1;
		lights = lights_copy.clone();
		let mut visited: HashMap<u32, u32> = HashMap::new();
		for id in corners.iter() {
			light_remover(*id, &connections, &mut lights, depth, &mut visited);
		}
	}
	
	let mut result: u32 = 0;
	for last in lights.iter() {
		result = *last;
	}
	
	return result;
}

fn light_remover(light: u32, connections: &HashMap<u32, Vec<u32>>, lights: &mut HashSet<u32>, depth: u32, visited: &mut HashMap<u32, u32>) {
	if (depth == 0) {return};
	if(visited.contains_key(&light) && *visited.get(&light).unwrap() >= depth) {
		return;
	}
	lights.remove(&light);
	visited.insert(light, depth);
	for id in connections.get(&light).unwrap() {
		light_remover(*id, connections, lights, depth-1, visited);
	}
}

fn partTwo(input: &str) -> String {
	let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();
	let mut lights: HashSet<u32> = HashSet::new();
	
	for line in input.lines() {
		let parts: Vec<&str> = line.split("-").collect();
		let light_id: u32 = parts[0].parse().unwrap();
		let other_ids: Vec<u32> = parts[1].split(",").map(|x| x.parse().unwrap()).collect();
		lights.insert(light_id);
		if (connections.contains_key(&light_id)) {
			connections.get_mut(&light_id).unwrap().extend(other_ids.clone());
		} else {
			connections.insert(light_id, other_ids.clone());
		}
		for id in other_ids.iter() {
			if (connections.contains_key(id)) {
				connections.get_mut(id).unwrap().push(light_id);
			} else {
				connections.insert(*id, Vec::from([light_id]));
			}
		}
	}
	
	let mut corners: Vec<u32> = Vec::new();
	for (key, value) in connections.iter() {
		if (value.len() == 2) {
			corners.push(*key);
		}
	}

	let mut edges: Vec<u32> = Vec::new();
	for (key, value) in connections.iter() {
		if (value.len() == 3) {
			edges.push(*key);
		}
	}
	
	let mut used: HashSet<u32> = HashSet::new();
	
	let mut first_row: Vec<u32> = Vec::new();
	first_row.push(corners[0]);
	used.insert(corners[0]);
	first_row.push(connections.get(&corners[0]).unwrap()[0]);
	used.insert(connections.get(&corners[0]).unwrap()[0]);
	let mut on_edge: bool = true;
	while(on_edge) {
		let last: u32 = *first_row.last().unwrap();
		let mut next: u32 = u32::MAX;
		for adjacent in connections.get(&last).unwrap() {
			if (used.contains(adjacent)) {
				continue;
			}
			let adjacent_count: u32 = connections.get(adjacent).unwrap().len() as u32;
			if (adjacent_count == 2) {
				on_edge = false;
				next = *adjacent;
			} else if (adjacent_count == 3){
				next = *adjacent;
			}
		}
		first_row.push(next);
		used.insert(next);
	}
	
	let mut grid: Vec<Vec<u32>> = Vec::new();
	grid.push(first_row.clone());
	let mut previous_row: Vec<u32> = first_row.clone();
	let mut current_row: Vec<u32> = Vec::new();
	let mut last: bool = false;
	while(!last) {
		let mut current = u32::MAX;
		for light in connections.get(&previous_row[0]).unwrap() {
			if (!used.contains(&light)) {
				current = *light;
				if(connections.get(&current).unwrap().len() == 2) {
					last = true;
				}
			}
		}
		
		if (!last) {
			current_row.push(current);
			used.insert(current);
			while(true) {
				let current_adj: Vec<u32> = connections.get(&current).unwrap().clone();
				let above_adj: Vec<u32> = connections.get(&previous_row[current_row.len()]).unwrap().clone();
				for c in current_adj {
					if (above_adj.contains(&c) && !used.contains(&c)) {
						current = c;
					}
				}
				current_row.push(current);
				used.insert(current);
				if (connections.get(&current).unwrap().len() == 3) {
					break;
				}
			}
		} else {
			current_row.push(current);
			used.insert(current);
			while(true) {
				let current_adj: Vec<u32> = connections.get(&current).unwrap().clone();
				for c in current_adj {
					if (!used.contains(&c)) {
						current = c;
					}
				}
				current_row.push(current);
				used.insert(current);
				if (connections.get(&current).unwrap().len() == 2) {
					break;
				}
			}
		}
		grid.push(current_row.clone());
		previous_row = current_row.clone();
		current_row = Vec::new();
	}
		
	while(!correct_vertical(&grid) || !correct_horizontal(&grid) || !correct_rotation(&grid)) {
		while(!correct_vertical(&grid) || !correct_horizontal(&grid)) {
			while(!correct_vertical(&grid)) {
				let mut new_grid: Vec<Vec<u32>> = vec![vec![0; grid.len()]; grid.len()];
				for i in 0..grid.len() {
					for j in 0..grid[i].len() {
						new_grid[grid.len() - j - 1][i] = grid[i][j];
					}
				}
				grid = new_grid.clone();
			}
			if (!correct_horizontal(&grid)) {
				let mut new_grid: Vec<Vec<u32>> = vec![vec![0; grid.len()]; grid.len()];
				for i in 0..grid.len() {
					for j in 0..grid[i].len() {
						new_grid[i][grid.len() - j - 1] = grid[i][j];
					}
				}
				grid = new_grid.clone();
			}
		}
		if (!correct_vertical(&grid)) {
			let mut new_grid: Vec<Vec<u32>> = vec![vec![0; grid.len()]; grid.len()];
			for i in 0..grid.len() {
				for j in 0..grid[i].len() {
					new_grid[grid.len() - i - 1][j] = grid[i][j];
				}
			}
			grid = new_grid.clone();
		}
	}

	
	
	let mut i1: i32 = i32::MAX;
	let mut j1: i32 = i32::MAX;
	let mut i2026: i32 = i32::MAX;
	let mut j2026: i32 = i32::MAX;
	for i in 0..grid.len() {
		for j in 0..grid[i].len() {
			if (grid[i][j] == 1) {
				i1 = i as i32;
				j1 = j as i32;
			}
			if (grid[i][j] == 2026) {
				i2026 = i as i32;
				j2026 = j as i32;
			}
		}
	}
	
	let i_offset: i32 = 47 - (i1 as i32);
	let j_offset: i32 = 30 - (j1 as i32);
	
	let result = format!("{},{}", (i2026 + i_offset), (j2026 + j_offset));
		
	return result;
}

fn correct_vertical(grid: &Vec<Vec<u32>>) -> bool {
	let mut i1: usize = usize::MAX;
	let mut i2: usize = usize::MAX;
	
	for i in 0..grid.len() {
		for j in 0..grid[i].len() {
			if (grid[i][j] == 1) {
				i1 = i;
			}
			if (grid[i][j] == 2) {
				i2 = i;
			}
		}
	}
	
	return ((i1 as i32) - (i2 as i32)) == 18; 
}

fn correct_horizontal(grid: &Vec<Vec<u32>>) -> bool {
	let mut j1: usize = usize::MAX;
	let mut j2: usize = usize::MAX;
	
	for i in 0..grid.len() {
		for j in 0..grid[i].len() {
			if (grid[i][j] == 1) {
				j1 = j;
			}
			if (grid[i][j] == 2) {
				j2 = j;
			}
		}
	}
	
	return ((j2 as i32) - (j1 as i32)) == 29;
}

fn correct_rotation(grid: &Vec<Vec<u32>>) -> bool {
	let mut i1: usize = usize::MAX;
	let mut j1: usize = usize::MAX;
	let mut i2: usize = usize::MAX;
	let mut j2: usize = usize::MAX;
	
	for i in 0..grid.len() {
		for j in 0..grid[i].len() {
			if (grid[i][j] == 1) {
				i1 = i;
				j1 = j;
			}
			if (grid[i][j] == 2) {
				i2 = i;
				j2 = j;
			}
		}
	}
	
	let i_diff: i32 = (i1 as i32) - (i2 as i32);
	let j_diff: i32 = (j2 as i32) - (j1 as i32);
	
	return (i_diff.abs() == 18 && j_diff.abs() == 29);
}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/06").trim();
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}
