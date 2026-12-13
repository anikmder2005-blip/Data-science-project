impl Solution {
    pub fn replace_digits(s: String) -> String {
        // Consume the String into its underlying Vec<u8> with zero allocation
        let mut bytes = s.into_bytes();

        // Step through odd indices and shift using ASCII byte math
        for i in (1..bytes.len()).step_by(2) {
            bytes[i] = bytes[i - 1] + (bytes[i] - b'0');
        }

        // Convert the valid ASCII bytes back into a String without reallocating.
        // We can also use `unsafe { String::from_utf8_unchecked(bytes) }` since
        // all resulting bytes are guaranteed to be ASCII lowercase letters ('a'..='z'),
        // though `String::from_utf8(bytes).unwrap()` is already O(n) and completely safe.
        String::from_utf8(bytes).unwrap()
    }
}