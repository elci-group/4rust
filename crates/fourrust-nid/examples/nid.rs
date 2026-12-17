//! Prints `NID  symbol` for each symbol given on the command line.
fn main() {
    for symbol in std::env::args().skip(1) {
        println!("{}  {symbol}", fourrust_nid::Nid::of(&symbol));
    }
}
