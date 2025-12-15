const std = @import("std");
const aoc = @import("aoc.zig");
const allocator = std.heap.page_allocator;
const input_path = "/home/user/AoC_Inputs/2025/12";

const Shape = struct{
	shape: [3][3]u8,
	size: u64
};

const Tree = struct{
	width: u64,
	height: u64,
	shape_nums: [6]u64
};

fn partOne(input: []const u8) u64 {
	var output: u64 = 0;
	var sections = std.mem.splitSequence(u8, input, "\n\n");
	var shapes: std.ArrayList(Shape) = .empty;
	var trees: std.ArrayList(Tree) = .empty;
	while(sections.next()) |section| {
		if(section[1] == ':') {
			//shape
			var shape = [3][3]u8{[_]u8{0, 0, 0}, [_]u8{0, 0, 0}, [_]u8{0, 0, 0}};
			shape[0][0] = section[3];
			shape[0][1] = section[4];
			shape[0][2] = section[5];
			shape[1][0] = section[7];
			shape[1][1] = section[8];
			shape[1][2] = section[9];
			shape[2][0] = section[11];
			shape[2][1] = section[12];
			shape[2][2] = section[13];
			var size: u64 = 0;
			for(shape) |line| {
				for(line) |char| {
					if(char == '#') {
						size += 1;
					}
				}
			}
			const temp = Shape{.shape = shape, .size = size};
			shapes.append(allocator, temp) catch {
				std.debug.print("failed appending to arraylist", .{}); };
		} else {
			//trees
			var lines = std.mem.splitAny(u8, section, "\n");
			while(lines.next()) |line| {
				var num: u64 = 0;
				var pos: u64 = 0;
				var tree = Tree{.width = 0, .height = 0, .shape_nums = [_]u64{0, 0, 0, 0, 0, 0}};
				for(line) |char| {
					if(pos == 0) {
						if(char == 'x') {
							tree.width = num;
							num = 0;
							pos = 1;
						} else {
							num *= 10;
							num += char-48;
						}
					} else if(pos == 1) {
						if(char == ':') {
							tree.height = num;
							num = 0;
						} else if(char == ' ') {
							pos = 2;
						} else {
							num *= 10;
							num += char-48;
						}
					} else {
						if(char == ' ') {
							tree.shape_nums[pos-2] = num;
							pos += 1;
							num = 0;
						} else {
							num *= 10;
							num += char-48;
						}
					}
				}
				if(pos == 7) {
					tree.shape_nums[pos-2] = num;
				} else {
					unreachable;
				}
				trees.append(allocator, tree) catch {
					std.debug.print("failed appending to arraylist", .{}); };
			}
		}
	}

	for(trees.items) |tree| {
		const possible_shapes: u64 = (tree.width/3) * (tree.height/3);
		const possible_spaces: u64 = tree.width * tree.height;
		var required_shapes: u64 = 0;
		var required_spaces: u64 = 0;
		for(0..tree.shape_nums.len) |i| {
			required_shapes += tree.shape_nums[i];
			required_spaces += (tree.shape_nums[i]*shapes.items[i].size);
		}
		if(possible_shapes >= required_shapes) {
			output += 1;
		} else if(possible_spaces < required_spaces) {
			//cant fit
		} else {
			unreachable;
		}
	}

	return output;
}

fn partTwo(input: []const u8) []const u8 {
	if(input.len > 0) {
		return "ggwp";
	}
	return "no input :(";
}


pub fn main() !void {
	const input: []const u8 = try aoc.readInput(input_path, allocator);
	const output_1 = partOne(input);
	const output_2 = partTwo(input);
	std.debug.print("Part 1: {}\nPart 2: {s}\n", .{output_1, output_2});
}
