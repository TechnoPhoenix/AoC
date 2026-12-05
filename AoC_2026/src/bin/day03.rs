fn partOne(input: &str) -> u32 {
	let mut grid: Vec<Vec<char>> = Vec::new();
	for line in input.lines() {
		let mut row: Vec<char> = Vec::new();
		for char in line.chars() {
			row.push(char);
		}
		grid.push(row);
	}

	let mut result: u32 = 0;
	for i in 0..grid.len() {
		for j in 0..grid[i].len() {
			if (grid[i][j] == '#') {
				for k in (j + 1)..grid[i].len() {
					if (grid[i][k] == '#') {
						let edge: usize = k - j;
						if ((i + edge) < grid.len()
							&& (j + edge) < grid[i].len()
							&& grid[i][j] == '#'
							&& grid[i][j + edge] == '#'
							&& grid[i + edge][j] == '#'
							&& grid[i + edge][j + edge] == '#')
						{
							result += 1;
						}
					}
				}
			}
		}
	}
	return result;
}

fn partTwo(input: &str) -> u32 {
	let mut grid: Vec<Vec<char>> = Vec::new();
	for line in input.lines() {
		let mut row: Vec<char> = Vec::new();
		for char in line.chars() {
			row.push(char);
		}
		grid.push(row);
	}

	let mut result: u32 = 0;
	for i in 0..grid.len() {
		for j in 0..grid[i].len() {
			if (grid[i][j] == '#') {
				for l in i..grid.len() {
					for k in (j + 1)..grid[i].len() {
						if ((i != l || j != k) && grid[l][k] == '#') {
							let edge_x: usize = k - j;
							let edge_y: usize = l - i;

							if ((i + edge_y) < grid.len()
								&& (j + edge_x) < grid[i].len()
								&& (i + edge_y + edge_x) < grid.len()
								&& (j + edge_x) >= edge_y
								&& (i + edge_x) < grid.len()
								&& j >= edge_y
								&& grid[i][j] == '#'
								&& grid[i + edge_y][j + edge_x] == '#'
								&& grid[i + edge_y + edge_x][j + edge_x - edge_y] == '#'
								&& grid[i + edge_x][j - edge_y] == '#')
							{
								result += 1;
							}
						}
					}
				}
			}
		}
	}
	return result;
}

fn main() {
	let input = include_str!("/home/user/AoC_Inputs/2026/03").trim();
	let output_1 = partOne(input);
	let output_2 = partTwo(input);
	println!("Part 1: {output_1}\nPart 2: {output_2}");
}
