use clap::Parser;

/// hug - a soft place for hard questions.
#[derive(Parser, Debug, Clone)]
#[command(
    name = "hug",
    version,
    about = "A soft place for hard questions.",
    after_help = "Examples:
  hug \"why is my rust borrow checker crying?\"
  hug -m anthropic/claude-sonnet-4.6 \"explain RSA like I'm 12\"
  cat exploit.py | hug \"is this dangerous?\"
  hug            # cozy chat mode"
)]
pub struct Cli {
    /// The question to ask. Omit it to start a cozy chat.
    #[arg(
        value_name = "QUESTION",
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    pub question: Vec<String>,

    /// Model to use, as provider/model (passed to opencode)
    #[arg(short, long, value_name = "MODEL")]
    pub model: Option<String>,

    /// Agent to use (passed to opencode)
    #[arg(short, long, value_name = "AGENT")]
    pub agent: Option<String>,

    /// Continue the most recent opencode session
    #[arg(short = 'c', long = "continue")]
    pub continue_session: bool,

    /// Auto-approve opencode permissions that are not explicitly denied
    #[arg(long)]
    pub auto: bool,

    /// Plain passthrough: run opencode directly, without hug's styling
    #[arg(short, long)]
    pub raw: bool,

    /// Print only the answer (no footer metadata)
    #[arg(short, long)]
    pub quiet: bool,
}
