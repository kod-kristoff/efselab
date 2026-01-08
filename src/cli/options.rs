#[derive(Debug, clap::Parser)]
/// Build a tagger module
pub struct Options {
    #[clap(long)]
    /// also build Python module
    pub python: bool,
    #[clap(long)]
    /// name of the module/executable
    pub name: Option<String>,
    #[clap(long, default_value = "cc")]
    /// C compiler
    pub cc: String,
    #[clap(long, default_value = "-Wall -Wno-unused-function -Ofast")]
    /// C compiler flags
    pub cflags: String,
    #[clap(long)]
    /// training file (only used with generic model)
    pub train: Option<String>,
    #[clap(long, default_value = "2")]
    /// number of tab-separated fields in training data
    pub n_train_fields: u8,
    #[clap(long, default_value = "4")]
    /// beam size of the decoder (recommended interval: 1--4)
    pub beam_size: u8,
    #[clap(long, default_value = "32")]
    /// number of bits for hashes
    pub hash_bits: u8,
    #[clap(long)]
    /// compile Python module but do not generate C code (assumed to exist)
    pub skip_generate: bool,
    #[clap(long)]
    /// generate C code but do not compile it
    pub skip_compile: bool,
}
