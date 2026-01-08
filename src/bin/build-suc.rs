use clap::Parser;
use efselab::cli::options;
use efselab::configuration::Configuration;

fn main() -> anyhow::Result<()> {
    let args = options::Options::parse();
    dbg!(&args);
    println!("build-suc");
    let config = Configuration::new("suc", args)?;
    dbg!(&config);
    if config.skip_generate {
        config.build();
        return Ok(());
    }
    Ok(())
}
