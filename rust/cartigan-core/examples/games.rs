//! Prints every game that the lower screen can follow.

use cartigan_core::live::Known;

fn main() {
    let all = Known::all();
    for (system, name) in &all {
        println!("{system}\t{name}");
    }
    println!("{} games, {} sheets", all.len(), Known::sheets().count());
}
