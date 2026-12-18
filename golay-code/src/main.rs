mod bits;
mod channel;
mod decoder;
mod encoder;
mod modes;

use channel::Channel;
use std::io::{self, Write};

enum Mode {
    Bits,
    Text,
    Image,
}

struct Config {
    seed: Option<u64>,
    mode: Mode,
}

fn parse_args() -> Config {
    let mut seed = None;
    let mut mode = Mode::Bits;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--seed" {
            let value = args.next().expect("--seed needs a number");
            seed = Some(value.parse().expect("seed must be a whole number"));
        } else if arg == "--mode" {
            let value = args.next().expect("--mode needs: bits, text, or image");
            mode = match value.as_str() {
                "bits" => Mode::Bits,
                "text" => Mode::Text,
                "image" => Mode::Image,
                _ => panic!("unknown mode '{value}'. Use bits, text, or image."),
            };
        }
    }

    Config { seed, mode }
}

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("cannot write to terminal");

    let mut line = String::new();
    let read = io::stdin().read_line(&mut line).expect("cannot read input");
    if read == 0 {
        std::process::exit(0);
    }
    line.trim().to_string()
}

fn read_pe() -> f64 {
    loop {
        let text = read_line("Error probability pe: ").replace(',', ".");
        match text.parse::<f64>() {
            Ok(pe) if (0.0..=1.0).contains(&pe) => return pe,
            _ => println!("Enter a number from 0 to 1."),
        }
    }
}

fn main() {
    let config = parse_args();
    let mut channel = Channel::new(read_pe(), config.seed);

    match config.mode {
        Mode::Bits => modes::run_bits(&mut channel, read_line),
        Mode::Text => modes::run_text(&mut channel, read_line),
        Mode::Image => modes::run_image(&mut channel, read_line),
    }
}
