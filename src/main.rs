use std::io::{self, Read, Write};
use std::collections::HashMap;

const MEMORY_SIZE: usize = 30_000;

fn main() {
    // Parse arguments
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <file>", args[0]);
        return;
    }

    // Load & Run program
    let mut interpreter = Interpreter::new(Mode::Release);
    let program = std::fs::read(&args[1]).unwrap();

    interpreter.load(program.into());
    interpreter.run();
    // interpreter.flush();
}

pub enum Mode {
    Debug,
    Release,
}

pub struct Interpreter {
    program: Vec<u8>,
    memory: [u8; MEMORY_SIZE],
    pc: usize,
    ptr: usize,
    loop_map: HashMap<usize, usize>,
    stdout: Vec<u8>,
    mode: Mode,
}

impl Interpreter {
    pub fn new(mode: Mode) -> Self {
        Self{
            program: Vec::new(),
            memory: [0; MEMORY_SIZE],
            pc: 0,
            ptr: 0,
            loop_map: HashMap::new(),
            stdout: Vec::new(),
            mode,
        }
    }

    pub fn load(&mut self, program: Vec<u8>) {
        self.program = program;
        self.analyze_loop_map();
    }

    pub fn run(&mut self) {
        while self.pc < self.program.len() {
            if matches!(self.mode, Mode::Debug) {
                self.print_before_state(8, self.program[self.pc]);
            }
            match self.program[self.pc] {
                b'>' => self.inc_ptr(),
                b'<' => self.dec_ptr(),
                b'+' => self.inc_val(),
                b'-' => self.dec_val(),
                b'.' => self.out_char(),
                b',' => self.inp_char(),
                b'[' => self.loop_start(),
                b']' => self.loop_end(),
                _ => (),
            }
            self.pc = self.pc.wrapping_add(1);

            if matches!(self.mode, Mode::Debug) {
                self.print_after_state(8);
            }
        }
    }

    pub fn dump(self) {
        println!("PROGRAM:\n{}", String::from_utf8_lossy(&self.program));
        println!("\n\n***************** MEMORY DUMP BEGIN *****************");
        for addr in 0..self.memory.len() {
            if addr % 0x10 == 0 { print!("\n{:04X}: ", addr); }
            print!("{:02X} ", self.memory[addr]);
        }
        println!("\n\n*****************  MEMORY DUMP END  *****************");
    }

    fn inc_ptr(&mut self) {
        self.ptr = self.ptr.wrapping_add(1);
    }

    fn dec_ptr(&mut self) {
        self.ptr = self.ptr.wrapping_sub(1);
    }

    fn inc_val(&mut self) {
        self.memory[self.ptr] = self.memory[self.ptr].wrapping_add(1);
    }

    fn dec_val(&mut self) {
        self.memory[self.ptr] = self.memory[self.ptr].wrapping_sub(1);
    }

    fn out_char(&mut self) {
        print!("{}", char::from(self.memory[self.ptr]));
        io::stdout().flush().unwrap();
        self.stdout.push(self.memory[self.ptr]);
    }

    fn inp_char(&mut self) {
        let mut input = [0u8; 1];
        let result = io::stdin().read_exact(&mut input);
        match result {
            Ok(_) => self.memory[self.ptr] = input[0],
            Err(_) => panic!("input character failed at {:04X}", self.pc),
        }
    }

    fn loop_start(&mut self) {
        if self.memory[self.ptr] == 0 {
           self.pc = self.loop_map[&self.pc];
        }
    }

    fn loop_end(&mut self) {
        self.pc = self.loop_map[&self.pc] - 1;
    }

    pub fn flush(self) {
        for ascii in self.stdout.iter() {
            print!("{}", char::from(*ascii));
        }
        println!();
    }

    fn analyze_loop_map(&mut self) {
        let mut loop_stack: Vec<usize> = Vec::new();
        for addr in 0..self.program.len() {
            match self.program[addr] {
                b'[' => loop_stack.push(addr),
                b']' => {
                    match loop_stack.pop() {
                        Some(pc) => {
                            self.loop_map.insert(pc, addr);
                            self.loop_map.insert(addr, pc);
                        },
                        None => panic!("invalid loop end at: {:04X}", addr),
                    };
                }
                _ => (),
            }
        }
    }

    fn print_before_state(&self, length: usize, code: u8) {
        print!("{:04X}: code = \"{}\" ptr = {:04X} memory: [", self.pc, char::from(code), self.ptr);
        for i in 0..length {
            print!("{:02X}", self.memory[i]);
            if i != 7 {
                print!(", ");
            }
        }
        print!("]");
    }

    fn print_after_state(&self, length: usize) {
        print!(" => {:04X}: ptr = {:04X} memory: [", self.pc, self.ptr);
        for i in 0..length {
            print!("{:02X}", self.memory[i]);
            if i != 7 {
                print!(", ");
            }
        }
        println!("]");
    }
}

