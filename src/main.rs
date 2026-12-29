//! Bounded transport shared by the command line and the browser worker.
use std::io::{self, BufRead, Read, Write};
fn main() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut line = Vec::new();
    const MAX: u64 = 256 * 1024;
    loop {
        line.clear();
        if input.by_ref().take(MAX + 1).read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if line.len() as u64 > MAX {
            writeln!(output, "{{\"error\":\"Request too large\"}}")?;
            break;
        }
        writeln!(output, "{}", worldcouncil::protocol::answer(&line))?;
    }
    Ok(())
}
