pub mod create_wb;
pub mod decrypt;
pub mod encrypt;
pub mod lattice;

pub use crate::decrypt::decrypt_message;
pub use crate::encrypt::encrypt_func;
pub use crate::lattice::{NTRUVector, PubEncData, WhiteData};

use ndarray::Array1;

/// Creates a whitebox configuration, generating public encryption data and whitebox data.
///
/// # Returns
/// A tuple containing:
/// - `PubEncData`: Public encryption parameters (degree, modulus, public keys).
/// - `WhiteData`: Whitebox data for decryption (root, unroot, ninv, beta, beta_p, etc.).
pub fn create_whitebox() -> (PubEncData, WhiteData) {
    create_wb::create_whitebox()
}

/// Encrypts a message using the provided public encryption data.
///
/// # Arguments
/// - `message`: The message as a string to be encrypted.
/// - `pub_enc_data`: The public encryption data containing degree, modulus, and public keys.
///
/// # Returns
/// A tuple of two `NTRUVector`s representing the ciphertext (a1, a2).
///
/// # Panics
/// Panics if the message is too long for the given degree.
pub fn encrypt_message(message: &str, pub_enc_data: &PubEncData) -> (NTRUVector, NTRUVector) {
    let message_bytes = message.as_bytes();
    let mut message_bits_vec = Vec::new();
    for byte in message_bytes {
        for i in 0..8 {
            message_bits_vec.push((byte >> i) & 1);
        }
    }
    let message_bits = Array1::from_vec(
        message_bits_vec
            .iter()
            .map(|&x| x as i64)
            .collect::<Vec<i64>>(),
    );

    if message_bits.len() > pub_enc_data.degree {
        panic!("Error: Message too long for encryption.");
    }

    let mut message_padded = Array1::zeros(pub_enc_data.degree);
    message_padded
        .slice_mut(ndarray::s![..message_bits.len()])
        .assign(&message_bits);

    encrypt_func(
        &message_padded,
        &pub_enc_data.pka,
        &pub_enc_data.pkb,
        pub_enc_data.degree,
        pub_enc_data.modulus,
    )
}

/// Decrypts a ciphertext using the provided whitebox data.
///
/// # Arguments
/// - `white_data`: The whitebox data required for decryption.
/// - `a1`: The first part of the ciphertext (NTRUVector).
/// - `a2`: The second part of the ciphertext (NTRUVector).
/// - `degree`: The degree of the NTRU polynomial.
/// - `modulus`: The modulus used in the NTRU scheme.
///
/// # Returns
/// The decrypted message as a string.
pub fn decrypt_to_text(
    white_data: &WhiteData,
    a1: &NTRUVector,
    a2: &NTRUVector,
    degree: usize,
    modulus: i64,
) -> String {
    let decrypted_message = decrypt_message(white_data, a1, a2, degree, modulus);
    let decrypted_message_str = decrypted_message
        .iter()
        .map(|&x| x.to_string())
        .collect::<String>();
    binary_to_text(decrypted_message_str)
        .trim_end_matches('\0')
        .to_string()
}

/// Converts a binary string to its ASCII text representation.
///
/// # Arguments
/// - `binary_str`: A string of binary digits (0s and 1s).
///
/// # Returns
/// The ASCII text decoded from the binary string.
pub fn binary_to_text(binary_str: String) -> String {
    let mut output = Vec::with_capacity(binary_str.len().div_ceil(8));
    for chunk in binary_str.as_bytes().chunks(8) {
        let mut value = 0u8;
        for (index, bit) in chunk.iter().enumerate() {
            if *bit == b'1' {
                value |= 1u8 << index;
            }
        }
        output.push(value);
    }
    String::from_utf8(output)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::Array1;

    fn key_bits(key: &[u8; 16]) -> Vec<i64> {
        key.iter()
            .flat_map(|byte| (0..8).map(move |i| ((byte >> i) & 1) as i64))
            .collect()
    }

    fn bits_to_key(bits: &Array1<i64>) -> [u8; 16] {
        let mut key = [0u8; 16];
        for (i, slot) in key.iter_mut().enumerate() {
            for j in 0..8 {
                *slot |= (bits[i * 8 + j].rem_euclid(2) as u8) << j;
            }
        }
        key
    }

    #[test]
    fn encrypt_decrypt_verifies_with_retry() {
        for _ in 0..2 {
            let (public, white) = create_whitebox();
            let mut verified = false;
            for _ in 0..25 {
                let key: [u8; 16] = rand::random();
                let mut message = vec![0i64; public.degree];
                for (i, bit) in key_bits(&key).into_iter().enumerate() {
                    message[i] = bit;
                }
                let message = Array1::from_vec(message);
                let (a1, a2) = encrypt_func(
                    &message,
                    &public.pka,
                    &public.pkb,
                    public.degree,
                    public.modulus,
                );
                let recovered = decrypt_message(&white, &a1, &a2, public.degree, public.modulus);
                if bits_to_key(&recovered) == key {
                    verified = true;
                    break;
                }
            }
            assert!(verified, "no verifiable key after 25 attempts");
        }
    }

    #[test]
    fn text_roundtrip() {
        let (public, white) = create_whitebox();
        let mut decoded = None;
        for _ in 0..50 {
            let (a1, a2) = encrypt_message("Hello, rPack!", &public);
            let text = decrypt_to_text(&white, &a1, &a2, public.degree, public.modulus);
            if text == "Hello, rPack!" {
                decoded = Some(text);
                break;
            }
        }
        assert_eq!(decoded.as_deref(), Some("Hello, rPack!"));
    }

    #[test]
    fn text_roundtrip_unicode() {
        let (public, white) = create_whitebox();
        let mut decoded = None;
        for _ in 0..50 {
            let (a1, a2) = encrypt_message("héllo ☃", &public);
            let text = decrypt_to_text(&white, &a1, &a2, public.degree, public.modulus);
            if text == "héllo ☃" {
                decoded = Some(text);
                break;
            }
        }
        assert_eq!(decoded.as_deref(), Some("héllo ☃"));
    }

    #[test]
    fn binary_text_is_little_endian() {
        assert_eq!(binary_to_text("10000000".to_string()), "\u{1}");
        assert_eq!(binary_to_text("01000000".to_string()), "\u{2}");
        assert_eq!(binary_to_text("11000000".to_string()), "\u{3}");
    }
}
