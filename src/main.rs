use std::{fs::File, io::Read, str::from_utf8};

fn get_lines_channel(file: &mut File) -> Vec<String> {
    let mut buffer = [0u8; 8];
    let mut result = Vec::new();
    let mut line = String::new();

    loop {
        let bytes_read = file.read(&mut buffer).unwrap();
        if bytes_read == 0 {
            break;
        }
        let bytes = &buffer[..bytes_read];

        if let Some(index) = bytes.iter().position(|x| *x == b'\n') {
            line.extend(from_utf8(&bytes[..index]));
            result.push(line);
            line = String::new();
            line.extend(from_utf8(&bytes[index + 1..]));
        } else {
            line.extend(from_utf8(&bytes));
        }
    }

    if !line.is_empty() {
        result.push(line);
    }

    return result;
}

fn main() {
    let mut file = File::open("messages.txt").unwrap();
    let lines = get_lines_channel(&mut file);

    lines.iter().for_each(|x| println!("read: {}", x));
}
