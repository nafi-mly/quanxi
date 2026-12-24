use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None | Some("-h" | "--help" | "help") => {
            println!(
                "quanxi {} — inference engine for local LLMs\n\nUsage: quanxi <command> [options]\n\nCommands:\n  run <model.gguf>   Run a model (M0: not implemented yet)\n  --version          Print version\n  --help             Print this help",
                quanxi_engine::VERSION
            );
        }
        Some("-V" | "--version") => println!("quanxi {}", quanxi_engine::VERSION),
        Some(command) => {
            eprintln!("quanxi: `{command}` is not implemented yet (M0 scaffold)");
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}
