#![allow(dead_code, unused_variables)]

use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};

enum Mode {
    Read,
    Write,
}

struct BitStream {
    file: File,
    buffer: Vec<u8>,
    buffer_size: usize,
    len: usize,
    mode: Mode,
}

impl BitStream {
    fn new(file_name: &str, mode: Mode) -> Self {
        match mode {
            Mode::Read => {
                let file = OpenOptions::new()
                    .read(true)
                    .write(false)
                    .create(false)
                    .open(file_name);

                match file {
                    Ok(file) => Self {
                        file,
                        buffer: vec![0; 256],
                        buffer_size: 256,
                        len: 0,
                        mode: Mode::Read,
                    },
                    Err(e) => {
                        panic!("{:?}", e);
                    }
                }
            }
            Mode::Write => {
                let file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .append(true)
                    .open(file_name)
                    .unwrap();

                Self {
                    file,
                    buffer: vec![0; 256],
                    buffer_size: 256,
                    len: 0,
                    mode: Mode::Write,
                }
            }
        }
    }

    fn change_file(&mut self, file_name: &str) {
        match File::open(file_name) {
            Ok(file) => {
                self.file = file;
                self.len = 0;
            }
            Err(e) => {
                panic!("{:?}", e);
            }
        }
    }

    fn read_bit_sequence(&mut self, bit_len: usize) -> Vec<u8> {
        let a: Vec<u8> = Vec::new();

        a
    }

    fn write_bit_sequence(&mut self, seq: &[u8], file_name: &str, bit_len: usize) {}

    fn close(&self) {}
}

fn main() {
    println!("Hello, world!");
}
