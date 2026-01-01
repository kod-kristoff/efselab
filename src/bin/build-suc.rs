use clap::Parser;
use efselab::cli::options;

fn main() {
    let args = options::Options::parse();
    dbg!(&args);
    println!("build-suc");
}
