use std::fs::File;
use std::io::{self, BufRead, BufReader};
fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    let lines = BufReader::new(file).lines().peekable();

    while lines.peek().is_some(){
        let line = lines.next().unwrap()?;
        let a = line.find("+");
        let ax = &line[a.ok_or(0) as usize..line.find(",").ok_or(0) as usize];
    }

    println!("ax {ax}");

    Ok(())
}