//! `hall-of-worlds-arena`: the headless arena and trainer for mobs' brains
//! (mob combat abilities plan PR 10), run through `cargo xtask arena`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(error) = server::arena::run(&args) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
