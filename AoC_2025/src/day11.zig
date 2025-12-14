const std = @import("std");
const aoc = @import("aoc.zig");
const allocator = std.heap.page_allocator;
const input_path = "/home/user/AoC_Inputs/2025/11";

var machines: std.AutoArrayHashMap(u32, []u32) = .init(allocator);
var cache: std.AutoArrayHashMap(u64, u64) = .init(allocator);
const you: u32 = (256*256*'y'+256*'o'+'u');
const out: u32 = (256*256*'o'+256*'u'+'t');
const svr: u32 = (256*256*'s'+256*'v'+'r');
const dac: u32 = (256*256*'d'+256*'a'+'c');
const fft: u32 = (256*256*'f'+256*'f'+'t');


fn partOne(input: []const u8) u64 {
	var lines = std.mem.splitAny(u8, input, "\n");
	while(lines.next()) |line| {
		var iter = std.mem.splitAny(u8, line, ":");
		const machine_str = std.mem.trim(u8, iter.next() orelse "", " ");
		const outputs_str = std.mem.trim(u8, iter.next() orelse "", " ");

		var machine: u32 = 0;
		for(machine_str) |char| {
			machine *= 256;
			machine += char;
		}
		var outputs: std.ArrayList(u32) = .empty;
		var output: u32 = 0;
		for(outputs_str) |char| {
			if(char == ' ') {
				outputs.append(allocator, output) catch {
					std.debug.print("failed appending to arraylist", .{}); };
				output = 0;
			} else {
				output *= 256;
				output += char;
			}
		}
		outputs.append(allocator, output) catch {
			std.debug.print("failed appending to arraylist", .{}); };
		const t = outputs.toOwnedSlice(allocator) catch {
			std.debug.print("failed arraylist to slice", .{});
			return 0; };
		machines.put(machine, t) catch {
			std.debug.print("failed putting into hashmap", .{}); };
	}

	const output: u64 = recursive_partOne(you);

	return output;
}

fn partTwo(input: []const u8) u64 {
	var lines = std.mem.splitAny(u8, input, "\n");
	while(lines.next()) |line| {
		var iter = std.mem.splitAny(u8, line, ":");
		const machine_str = std.mem.trim(u8, iter.next() orelse "", " ");
		const outputs_str = std.mem.trim(u8, iter.next() orelse "", " ");

		var machine: u32 = 0;
		for(machine_str) |char| {
			machine *= 256;
			machine += char;
		}
		var outputs: std.ArrayList(u32) = .empty;
		var output: u32 = 0;
		for(outputs_str) |char| {
			if(char == ' ') {
				outputs.append(allocator, output) catch {
					std.debug.print("failed appending to arraylist", .{}); };
				output = 0;
			} else {
				output *= 256;
				output += char;
			}
		}
		outputs.append(allocator, output) catch {
			std.debug.print("failed appending to arraylist", .{}); };
		const t = outputs.toOwnedSlice(allocator) catch {
			std.debug.print("failed arraylist to slice", .{});
			return 0; };
		machines.put(machine, t) catch {
			std.debug.print("failed putting into hashmap", .{}); };
	}

	const output: u64 = recursive_partTwo(svr, false, false);

	return output;
}

fn recursive_partOne(machine: u32) u64 {
	if(machine == out) {
		return 1;
	}
	var result: u64 = 0;
	const temp = machines.get(machine) orelse &.{};
	for(temp) |next| {
		result += recursive_partOne(next);
	}
	return result;
}

fn recursive_partTwo(machine: u32, dac_f: bool, fft_f: bool) u64 {
	if(machine == out) {
		if(dac_f and fft_f) {
			return 1;
		}
		return 0;
	}
	var key: u64 = @intCast(machine);
	key *= 256;
	if(dac_f) { key += 1; }
	key *= 2;
	if(fft_f) { key += 1; }
	if(cache.contains(key)) {
		const t = cache.get(key) orelse 12345678987654321;
		return t;
	}
	var dac_flag = dac_f;
	var fft_flag = fft_f;
	if(machine == dac) {
		dac_flag = true;
	}
	if(machine == fft) {
		fft_flag = true;
	}
	var result: u64 = 0;
	const outputs = machines.get(machine) orelse &.{};
	for(outputs) |next| {
		result += recursive_partTwo(next, dac_flag, fft_flag);
	}
	cache.put(key, result) catch {
		std.debug.print("failed putting into hashmap", .{}); };
	return result;
}

pub fn main() !void {
	const input: []const u8 = try aoc.readInput(input_path, allocator);
	const output_1 = partOne(input);
	const output_2 = partTwo(input);
	std.debug.print("Part 1: {}\nPart 2: {}\n", .{output_1, output_2});
}
