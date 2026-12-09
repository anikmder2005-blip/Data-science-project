impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let mut table = [0u64; 62];
        for mapping in mappings {
            let from = Self::lower(&(mapping[0] as u8)) as usize;
            let to = Self::lower(&(mapping[1] as u8)) as u64;
            table[from] |= 1 << to;
        }

        let s = s
            .as_bytes()
            .into_iter()
            .map(Self::lower)
            .collect::<Vec<u8>>();
        let sub = sub
            .as_bytes()
            .into_iter()
            .map(Self::lower)
            .collect::<Vec<u8>>();

        for i in 0..s.len() - sub.len() + 1 {
            let target = &s[i..i + sub.len()];
            let mut cando = true;
            for j in 0..sub.len() {
                if target[j] == sub[j] {
                    continue;
                }
                if table[sub[j] as usize] & (1 << target[j] as u64) == 0 {
                    cando = false;
                    break;
                }
            }
            if cando {
                return true;
            }
        }
        false
    }

    fn lower(c: &u8) -> u8 {
        if *c >= b'0' && *c <= b'9' {
            c - b'0'
        } else if *c >= b'a' && *c <= b'z' {
            c - b'a' + 10
        } else if *c >= b'A' && *c <= b'Z' {
            c - b'A' + 36
        } else {
            panic!("{} is not a valid character", *c as char);
        }
    }
}