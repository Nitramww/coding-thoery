pub fn parse_bits(text: &str, len: usize) -> Option<Vec<u8>> {
    let mut bits = Vec::new();
    for c in text.chars() {
        match c {
            '0' => bits.push(0),
            '1' => bits.push(1),
            _ => return None,
        }
    }
    if bits.len() == len { Some(bits) } else { None }
}

pub fn show(bits: &[u8]) -> String {
    let mut text = String::new();
    for bit in bits {
        text.push(if *bit == 1 { '1' } else { '0' });
    }
    text
}

pub fn bytes_to_bits(bytes: &[u8]) -> Vec<u8> {
    let mut bits = Vec::with_capacity(bytes.len() * 8);
    for &byte in bytes {
        for shift in (0..8).rev() {
            bits.push((byte >> shift) & 1);
        }
    }
    bits
}

pub fn bits_to_bytes(bits: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(bits.len() / 8);
    for chunk in bits.chunks(8) {
        if chunk.len() < 8 {
            break;
        }
        let mut byte = 0u8;
        for &bit in chunk {
            byte = (byte << 1) | bit;
        }
        bytes.push(byte);
    }
    bytes
}
