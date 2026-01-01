#[derive(Debug, clap::Parser)]
/// Build a tagger module
pub struct Options {
    #[clap(long)]
    /// also build Python module
    python: bool,
    #[clap(long)]
    /// name of the module/executable
    name: Option<String>,
    #[clap(long, default_value = "cc")]
    /// C compiler
    cc: String,
    #[clap(long, default_value = "-Wall -Wno-unused-function -Ofast")]
    /// C compiler flags
    cflags: String,
    #[clap(long)]
    /// training file (only used with generic model)
    train: Option<String>,
    #[clap(long, default_value = "2")]
    /// number of tab-separated fields in training data
    n_train_fields: u8,
    #[clap(long, default_value = "4")]
    /// beam size of the decoder (recommended interval: 1--4)
    beam_size: u8,
    #[clap(long, default_value = "32")]
    /// number of bits for hashes
    hash_bits: u8,
    #[clap(long)]
    /// compile Python module but do not generate C code (assumed to exist)
    skip_generate: bool,
    #[clap(long)]
    /// generate C code but do not compile it
    skip_compile: bool,
}
