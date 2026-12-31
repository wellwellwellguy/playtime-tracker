use std::fmt::Write;

pub struct CodecPipeline {
    pub salt: u8,
}

impl CodecPipeline {
    pub fn new(salt: u8) -> Self {
        Self { salt }
    }

    pub fn encode_layered(&self, input: &str) -> String {
        let mut hex_buf = String::with_capacity(input.len() * 2);
        for (idx, byte) in input.bytes().enumerate() {
            let masked = byte ^ self.salt.wrapping_add((idx % 13) as u8);
            let _ = write!(&mut hex_buf, "{:02x}", masked);
        }
        hex_buf
    }

    pub fn decode_layered(&self, hex_input: &str) -> Result<String, String> {
        if hex_input.len() % 2 != 0 {
            return Err("Incomplete hex stream".into());
        }

        let mut out = Vec::with_capacity(hex_input.len() / 2);
        let bytes = hex_input.as_bytes();

        for (idx, chunk) in bytes.chunks_exact(2).enumerate() {
            let hi = hex_val(chunk[0]).ok_or("Invalid high nibble")?;
            let lo = hex_val(chunk[1]).ok_or("Invalid low nibble")?;
            let masked = (hi << 4) | lo;
            let unmasked = masked ^ self.salt.wrapping_add((idx % 13) as u8);
            out.push(unmasked);
        }

        String::from_utf8(out).map_err(|e| format!("UTF-8 error: {e}"))
    }

    pub fn checksum(&self, value: &str) -> u64 {
        value.bytes().enumerate().fold(0xcbf29ce484222325u64, |acc, (i, b)| {
            acc.wrapping_mul(0x100000001b3).wrapping_add((b as u64) ^ (i as u64 + 1))
        })
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}