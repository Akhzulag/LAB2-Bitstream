#![allow(dead_code, unused_variables)]

use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};

enum Mode {
    Read,
    Write,
}

const BUFFER_SIZE: usize = 256;

struct BitStream {
    file: File,
    buffer: Vec<u8>,
    index_buf: usize,
    point_bit: usize,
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
                        buffer: vec![0; BUFFER_SIZE],
                        index_buf: 0,
                        point_bit: 0,
                        mode: Mode::Read,
                    },
                    Err(e) => {
                        panic!("{:?}", e);
                    }
                }
            }
            Mode::Write => {
                let file = OpenOptions::new()
                    .create(true)
                    .read(false)
                    .append(true)
                    .open(file_name)
                    .unwrap();
                Self {
                    file,
                    buffer: vec![0; BUFFER_SIZE],
                    index_buf: 0,
                    point_bit: 0,
                    mode: Mode::Write,
                }
            }
        }
    }

    fn change_file(&mut self, file_name: &str, mode: Option<Mode>) {
        match File::open(file_name) {
            Ok(file) => {
                self.file = file;
                self.point_bit = 0;
                if let Some(mode) = mode {
                    self.mode = mode;
                }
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

    fn write_bit_sequence(&mut self, seq: &[u8], mut bit_len: usize) -> std::io::Result<()> {
        match self.mode {
            Mode::Read => {
                println!("Даний бітовий потік може лише зчитувати дані з файла");
            }
            Mode::Write => {
                let mut i = 0;
                let mut cut1 = 0xff;
                let mut cut2 = 0xff;
                let copy = self.point_bit;
                //self.point_bit = (self.point_bit + bit_len) % 8;

                let mut cut_bit = 8;
                while bit_len > 0 {
                    if bit_len < 8 {
                        let shift = bit_len + copy;
                        self.point_bit = (self.point_bit + bit_len) % 8;
                        if shift > 8 {
                            cut2 >>= 8 - (shift & 7);
                        } else {
                            cut_bit = bit_len;
                            cut1 >>= 8 - cut_bit;
                            cut2 = 0;
                        }
                    }
                    self.buffer[self.index_buf] |= (seq[i] & cut1) << copy;
                    if cut1 == 0xff {
                        self.index_buf += 1;
                    }

                    if self.index_buf == BUFFER_SIZE {
                        self.file.write_all(&self.buffer)?;
                        self.buffer = vec![0; BUFFER_SIZE];
                        self.index_buf = 0;
                    }

                    if cut1 == 0xff && copy != 0 {
                        self.buffer[self.index_buf] |= seq[i] >> (8 - copy) & (0xff >> (8 - copy));
                    }
                    bit_len -= cut_bit;
                    i += 1;
                }
            }
        }
        Ok(())
    }

    fn close(&self) {}
}

fn main() {
    let mut a = BitStream::new("test", Mode::Write);
    let a1 = [0xe1, 0x01];
    let a2 = [0xee, 0x05];
    a.write_bit_sequence(&a1, 5).unwrap();
    println!("{:?}", a.buffer);
    a.write_bit_sequence(&a2, 11);
    println!("{:?}", a.buffer);
}
