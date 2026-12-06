
pub fn generate_str(min_len: i32, max_len: i32, chars: &[u8]) -> String {
    let char_count = chars.len();
    let str_len = rand::random_range(min_len..max_len);
    
    let mut str = String::new();
    
    for _ in 0..str_len {
        let i = rand::random_range(0..char_count);
        str.push(chars[i] as char);
    }

    str.push(' ');

    str
}