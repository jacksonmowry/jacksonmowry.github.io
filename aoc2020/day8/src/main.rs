const INPUT: &str = include_str!("../.part1.input");

fn main() {
    part1();
    part2();
}

#[derive(Clone)]
enum Instruction {
    Nop,
    Acc,
    Jmp,
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        match value {
            "nop" => Self::Nop,
            "acc" => Self::Acc,
            "jmp" => Self::Jmp,
            _ => panic!(),
        }
    }
}

fn part1() {
    let mut acc: i64 = 0;
    let mut pc: usize = 0;

    let mut program = INPUT
        .trim()
        .lines()
        .map(|line| line.split_once(" ").unwrap())
        .map(|p| (Instruction::from(p.0), p.1.parse::<i64>().unwrap(), 0usize))
        .collect::<Vec<_>>();

    loop {
        let old_pc = {
            let (inst, imm, exe_count) = &program[pc];

            if *exe_count != 0 {
                println!("part1: {acc}");
                return;
            }

            let old_pc = pc;
            match inst {
                Instruction::Nop => pc += 1,
                Instruction::Acc => {
                    acc += imm;
                    pc += 1;
                }
                Instruction::Jmp => pc = ((pc as i64) + imm) as usize,
            }

            old_pc
        };

        program[old_pc].2 += 1;
    }
}

fn part2() {
    let program = INPUT
        .trim()
        .lines()
        .map(|line| line.split_once(" ").unwrap())
        .map(|p| (Instruction::from(p.0), p.1.parse::<i64>().unwrap(), 0usize))
        .collect::<Vec<_>>();

    for pos in (0..program.len()).rev() {
        // Attempt to change the instruction from nop -> jmp or jmp -> nop
        let inst_type = &program[pos].0;
        match inst_type {
            Instruction::Nop | Instruction::Jmp => {
                let mut new_program = program.clone();
                new_program[pos].0 = if matches!(inst_type, Instruction::Nop) {
                    Instruction::Jmp
                } else {
                    Instruction::Nop
                };

                match execute(&mut new_program) {
                    Some(acc) => {
                        println!("part2: {acc}");
                        return;
                    }
                    None => continue,
                }
            }
            Instruction::Acc => continue,
        }
    }
}

fn execute(program: &mut Vec<(Instruction, i64, usize)>) -> Option<i64> {
    let mut acc: i64 = 0;
    let mut pc: usize = 0;

    while pc < program.len() {
        let old_pc = {
            let (inst, imm, exe_count) = &program[pc];

            if *exe_count != 0 {
                return None;
            }

            let old_pc = pc;
            match inst {
                Instruction::Nop => pc += 1,
                Instruction::Acc => {
                    acc += imm;
                    pc += 1;
                }
                Instruction::Jmp => pc = ((pc as i64) + imm) as usize,
            }

            old_pc
        };

        program[old_pc].2 += 1;
    }

    Some(acc)
}
