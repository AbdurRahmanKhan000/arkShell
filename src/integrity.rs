//! A fingerprint seal for the delivered program file.
//!
//! The copy that is handed to users carries a small trailer at the end of
//! the file: a magic marker and the SHA-256 fingerprint of everything
//! before it. At start the program reads its own file and checks the
//! fingerprint. If the file has been changed, the program says so in one
//! plain line and does not run.
//!
//! A copy built from source has no trailer and runs normally, so building
//! and testing from source is unaffected. Only the stamped delivery copy
//! enforces the check. The trailer is added after building with
//! `tools/stamp.py`; the Windows program loader ignores data after the
//! program image, so the icon and version details are untouched.
//!
//! This is tamper evidence, not a lock: it catches a changed logo, a
//! changed command list or any other changed byte in a copy that still
//! carries its seal. Removing the seal makes the copy look like a source
//! build, which is why the fingerprint of the delivered file is also
//! published for people to compare.

/// Marker at the start of the trailer.
pub const MAGIC: &[u8; 16] = b"SEALED-EXE-v1\0\0\0";
/// Size of the trailer: the marker plus a SHA-256 fingerprint.
pub const TRAILER_LEN: usize = 16 + 32;

/// What the check of a program file found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seal {
    /// No trailer: a copy built from source. It runs normally.
    Unstamped,
    /// The trailer is present and the fingerprint matches.
    Genuine,
    /// The trailer is present but the file does not match it.
    Changed,
}

/// The trailer for a program file with these contents.
pub fn trailer_for(contents: &[u8]) -> [u8; TRAILER_LEN] {
    let mut trailer = [0u8; TRAILER_LEN];
    trailer[..16].copy_from_slice(MAGIC);
    trailer[16..].copy_from_slice(&sha256(contents));
    trailer
}

/// Checks the contents of a program file against its trailer, if it has one.
pub fn check(contents: &[u8]) -> Seal {
    if contents.len() < TRAILER_LEN {
        return Seal::Unstamped;
    }
    let split = contents.len() - TRAILER_LEN;
    let (body, trailer) = contents.split_at(split);
    if &trailer[..16] != MAGIC {
        return Seal::Unstamped;
    }
    if trailer[16..] == sha256(body) {
        Seal::Genuine
    } else {
        Seal::Changed
    }
}

/// Checks this running program's own file. A file that cannot be read is
/// treated as a source build: the check must never stop a genuine copy
/// from starting because of a reading problem.
pub fn check_own_file() -> Seal {
    let Ok(path) = std::env::current_exe() else {
        return Seal::Unstamped;
    };
    match std::fs::read(path) {
        Ok(contents) => check(&contents),
        Err(_) => Seal::Unstamped,
    }
}

/// The SHA-256 fingerprint of `data`, written here so the program needs
/// no extra library for one small job.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h) = (
            state[0], state[1], state[2], state[3], state[4], state[5], state[6], state[7],
        );
        for i in 0..64 {
            let big_s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(big_s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let big_s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = big_s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut out = [0u8; 32];
    for (i, value) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn sha256_matches_the_known_answers() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // 56 bytes: the padding spills into a second block.
        assert_eq!(
            hex(&sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(
            hex(&sha256(&vec![b'a'; 1_000_000])),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    fn sealed(body: &[u8]) -> Vec<u8> {
        let mut file = body.to_vec();
        file.extend_from_slice(&trailer_for(body));
        file
    }

    #[test]
    fn a_sealed_file_is_genuine() {
        assert_eq!(check(&sealed(b"program bytes")), Seal::Genuine);
        assert_eq!(check(&sealed(b"")), Seal::Genuine);
    }

    #[test]
    fn one_changed_byte_is_found() {
        let mut file = sealed(b"program bytes with a logo and a command list");
        file[10] ^= 0x01;
        assert_eq!(check(&file), Seal::Changed);
        // A changed byte inside the fingerprint itself is found too.
        let mut file = sealed(b"program bytes");
        let last = file.len() - 1;
        file[last] ^= 0x80;
        assert_eq!(check(&file), Seal::Changed);
    }

    #[test]
    fn a_file_without_a_seal_runs_as_a_source_build() {
        assert_eq!(check(b"program bytes"), Seal::Unstamped);
        assert_eq!(check(b""), Seal::Unstamped);
        assert_eq!(check(&[0u8; TRAILER_LEN - 1]), Seal::Unstamped);
        // The wrong marker is not a seal.
        let mut file = sealed(b"program bytes");
        let marker = file.len() - TRAILER_LEN;
        file[marker] = b'X';
        assert_eq!(check(&file), Seal::Unstamped);
        // A cut-short sealed file no longer carries its marker at the
        // end, so it reads as a source build; the published fingerprint
        // is what catches that case.
        let file = sealed(b"program bytes");
        assert_eq!(check(&file[..file.len() - 10]), Seal::Unstamped);
    }
}
