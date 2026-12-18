use crate::encoder::B;

const HALF_LEN: usize = 12;

fn weight(bits: &[u8]) -> usize {
    let mut ones = 0;
    for &bit in bits {
        if bit == 1 {
            ones += 1;
        }
    }
    ones
}

fn xor_vectors(left: &[u8], right: &[u8]) -> Vec<u8> {
    assert_eq!(left.len(), right.len(), "vectors must have the same length");

    let mut result = Vec::with_capacity(left.len());
    for (a, b) in left.iter().zip(right.iter()) {
        result.push(a ^ b);
    }
    result
}

fn multiply_by_b(u: &[u8]) -> Vec<u8> {
    assert_eq!(u.len(), HALF_LEN, "input vector must have 12 bits");

    let mut product = vec![0; HALF_LEN];
    for col in 0..HALF_LEN {
        let mut parity = 0;
        for row in 0..HALF_LEN {
            parity ^= u[row] & B[row][col];
        }
        product[col] = parity;
    }
    product
}

fn unit_vector_12(index: usize) -> Vec<u8> {
    let mut e = vec![0; HALF_LEN];
    e[index] = 1;
    e
}

fn concat_halves(left: Vec<u8>, right: Vec<u8>) -> Vec<u8> {
    let mut combined = Vec::with_capacity(left.len() + right.len());
    combined.extend(left);
    combined.extend(right);
    combined
}

fn find_weight_two_with_row(base: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    for i in 0..HALF_LEN {
        let candidate = xor_vectors(base, &B[i]);
        if weight(&candidate) <= 2 {
            return Some((candidate, unit_vector_12(i)));
        }
    }
    None
}

fn error_pattern(w: &[u8]) -> Vec<u8> {
    assert_eq!(w.len(), HALF_LEN * 2, "word must have 24 bits");

    let zero = vec![0; HALF_LEN];
    let left_half = &w[..HALF_LEN];
    let right_half = &w[HALF_LEN..];

    // Step 1
    let s = xor_vectors(left_half, &multiply_by_b(right_half));

    // Step 2
    if weight(&s) <= 3 {
        return concat_halves(s, zero);
    }

    // Step 3
    if let Some((t, unit)) = find_weight_two_with_row(&s) {
        return concat_halves(t, unit);
    }

    // Step 4
    let sb = multiply_by_b(&s);

    // Step 5
    if weight(&sb) <= 3 {
        return concat_halves(zero, sb);
    }

    // Step 6
    if let Some((t, unit)) = find_weight_two_with_row(&sb) {
        return concat_halves(unit, t);
    }

    // Step 7: unreachable for valid C23 words
    unreachable!("retransmission is never needed for C23");
}

// Algorithm 3.7.1: returns the closest C23 codeword
pub fn decode(received: &[u8]) -> Vec<u8> {
    assert_eq!(received.len(), 23, "received word must be 23 bits");

    // Step 1: append a parity bit so the 24-bit word has odd weight
    let mut w = received.to_vec();
    let parity_bit = if weight(received) % 2 == 0 { 1 } else { 0 };
    w.push(parity_bit);

    // Step 2: decode in C24 and remove the parity bit (Step 3)
    let error = error_pattern(&w);
    let mut codeword = xor_vectors(&w, &error);
    codeword.pop();
    codeword
}
