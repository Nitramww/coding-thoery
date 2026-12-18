use crate::bits::{bits_to_bytes, bytes_to_bits, parse_bits, show};
use crate::channel::Channel;
use crate::{decoder, encoder};
use std::fs;
use std::process::Command;

struct TransmitResult {
    corrected_bytes: Vec<u8>,
    uncorrected_bytes: Vec<u8>,
    total_errors: usize,
    padding_bits: usize,
}

fn transmit_bytes(bytes: &[u8], channel: &mut Channel) -> TransmitResult {
    let original_bits = bytes_to_bits(bytes);
    let total_bits = original_bits.len();

    let remainder = total_bits % 12;
    let padding_bits = if remainder == 0 { 0 } else { 12 - remainder };

    let mut corrected_bits = Vec::with_capacity(total_bits + padding_bits);
    let mut uncorrected_bits = Vec::with_capacity(total_bits + padding_bits);
    let mut total_errors = 0;

    for chunk in original_bits.chunks(12) {
        let mut block = chunk.to_vec();
        while block.len() < 12 {
            block.push(0);
        }

        let codeword = encoder::encode(&block);
        let (received, errors) = channel.send(&codeword);
        total_errors += errors.len();

        // Received vector without error correction
        uncorrected_bits.extend_from_slice(&received[..12]);

        // Full Golay C23 decoding with error correction
        let decoded = decoder::decode(&received);
        corrected_bits.extend_from_slice(&decoded[..12]);
    }

    corrected_bits.truncate(corrected_bits.len() - padding_bits);
    uncorrected_bits.truncate(uncorrected_bits.len() - padding_bits);

    TransmitResult {
        corrected_bytes: bits_to_bytes(&corrected_bits),
        uncorrected_bytes: bits_to_bytes(&uncorrected_bits),
        total_errors,
        padding_bits,
    }
}

fn open_file(path: &str) {
    #[cfg(target_os = "windows")]
    let status = Command::new("cmd").args(["/C", "start", "", path]).status();

    #[cfg(target_os = "macos")]
    let status = Command::new("open").arg(path).status();

    #[cfg(all(unix, not(target_os = "macos")))]
    let status = Command::new("xdg-open").arg(path).status();

    if let Err(err) = status {
        println!("Could not open '{path}' automatically: {err}");
    }
}

fn combine_with_header(header: &[u8], body: &[u8]) -> Vec<u8> {
    let mut file_bytes = Vec::with_capacity(header.len() + body.len());
    file_bytes.extend_from_slice(header);
    file_bytes.extend_from_slice(body);
    file_bytes
}

fn bmp_24bit_header_len(bytes: &[u8]) -> Result<usize, &'static str> {
    if bytes.len() < 34 {
        return Err("file too short to be 24 bit BMP");
    }
    if &bytes[0..2] != b"BM" {
        return Err("file doesn't have 'BM' BMP header");
    }

    let bpp = u16::from_le_bytes([bytes[28], bytes[29]]);
    if bpp != 24 {
        return Err("only support 24 bit (24 bpp) BMP format");
    }

    let compression = u32::from_le_bytes([bytes[30], bytes[31], bytes[32], bytes[33]]);
    if compression != 0 {
        return Err("file is compressed");
    }

    let pixel_offset = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;
    if pixel_offset < 54 || pixel_offset > bytes.len() {
        return Err("wrong pixel offset in BMP header");
    }

    Ok(pixel_offset)
}

pub fn run_bits(channel: &mut Channel, read_line: fn(&str) -> String) {
    let message = loop {
        match parse_bits(&read_line("Message (12 bits): "), 12) {
            Some(bits) => break bits,
            None => println!("Enter exactly 12 characters, each 0 or 1."),
        }
    };

    let codeword = encoder::encode(&message);
    println!("Encoded:  {}", show(&codeword));

    let (mut received, mut errors) = channel.send(&codeword);
    println!("Received: {}", show(&received));
    println!("Errors: {}, positions: {:?}", errors.len(), errors);

    loop {
        let text = read_line("New received vector (Enter to keep): ");
        if text.is_empty() {
            break;
        }
        match parse_bits(&text, 23) {
            Some(bits) => {
                received = bits;
                errors = Vec::new();
                for i in 0..23 {
                    if received[i] != codeword[i] {
                        errors.push(i + 1);
                    }
                }
                println!("Errors: {}, positions: {:?}", errors.len(), errors);
                break;
            }
            None => println!("Enter exactly 23 characters, each 0 or 1."),
        }
    }

    let decoded = decoder::decode(&received);
    println!("Decoded codeword: {}", show(&decoded));
    println!("Decoded message:  {}", show(&decoded[..12]));
}

pub fn run_text(channel: &mut Channel, read_line: fn(&str) -> String) {
    let text = read_line("Message text: ");
    let result = transmit_bytes(text.as_bytes(), channel);

    let uncorrected_text = String::from_utf8_lossy(&result.uncorrected_bytes);
    let corrected_text = String::from_utf8_lossy(&result.corrected_bytes);

    println!("Padding bits (uncorrupted): {}", result.padding_bits);
    println!("Total channel bit errors: {}", result.total_errors);
    println!("Uncorrected text: {uncorrected_text}");
    println!("Corrected text:   {corrected_text}");
}

pub fn run_image(channel: &mut Channel, read_line: fn(&str) -> String) {
    let input_path = read_line("Input BMP path (24-bit): ");
    let uncorrected_path = read_line("Output uncorrected BMP path: ");
    let corrected_path = read_line("Output error-corrected BMP path: ");

    let input_bytes = fs::read(&input_path).expect("cannot read input image");
    let header_len = bmp_24bit_header_len(&input_bytes).expect("invalid 24-bit BMP file");

    let header = &input_bytes[..header_len];
    let pixels = &input_bytes[header_len..];

    let result = transmit_bytes(pixels, channel);

    let uncorrected_file = combine_with_header(header, &result.uncorrected_bytes);
    let corrected_file = combine_with_header(header, &result.corrected_bytes);

    fs::write(&uncorrected_path, &uncorrected_file).expect("cannot write uncorrected BMP");
    fs::write(&corrected_path, &corrected_file).expect("cannot write error-corrected BMP");

    open_file(&uncorrected_path);
    open_file(&corrected_path);

    println!(
        "24-bit BMP header kept intact ({header_len} bytes), padding bits: {}",
        result.padding_bits
    );
    println!(
        "Total channel bit errors in pixels: {}",
        result.total_errors
    );
    println!("Saved uncorrected BMP to:     {uncorrected_path}");
    println!("Saved error-corrected BMP to: {corrected_path}");
}
