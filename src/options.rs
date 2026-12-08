use clap::Parser;

#[derive(Debug, Parser)]
pub struct Options {
    #[arg(short = 'f', long = "PATH")]
    pub paths: Vec<String>,

    /// match the file name with glob PATTERN
    #[arg(long = "name", value_name = "PATTERN")]
    pub name: Option<String>,

    /// match the full path with glob pattern
    #[arg(long = "path", value_name = "PATTERN")]
    pub path: Option<String>,

    /// match the full path with regex pattern
    #[arg(long = "regex", value_name = "PATTERN")]
    pub regex: Option<String>,

    #[arg(long = "depth", value_name = "N")]
    pub depth: Option<usize>,

    #[arg(long = "min_depth", default_value_t = 0)]
    pub mindepth: usize,

    #[arg(long = "max_depth", value_name = "N")]
    pub maxdepth: Option<usize>,

    #[arg(long = "user", value_name = "UNAME")]
    pub user: Option<String>,
}
