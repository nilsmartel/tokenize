use std::fs;
use std::io::Read;
use std::io::stdin;
use word_iter::*;

fn main() {
    let input = if let Some(path) = std::env::args().nth(1) {
        fs::read_to_string(path).expect("read file")
    } else {
        let mut buf = String::with_capacity(512);
        stdin().read_to_string(&mut buf).expect("read stdin");
        buf
    };

    for f in input.words() {
        println!("{}", f);
    }
}
