//! Command-line interface for quanxi.

use std::env;
use std::error::Error;
use std::io;
use std::process::ExitCode;

use quanxi_engine::model::gguf::GgufFile;

const USAGE: &str = "usage: qx <inspect|tensors> <model.gguf>";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("qx: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let command = arguments
        .next()
        .ok_or_else(|| invalid_input("missing command"))?;
    let path = arguments
        .next()
        .ok_or_else(|| invalid_input("missing model path"))?;
    if arguments.next().is_some() {
        return Err(invalid_input("too many arguments").into());
    }

    let bytes = std::fs::read(&path)?;
    let gguf = GgufFile::parse(&bytes)?;

    match command.as_str() {
        "inspect" => inspect(&gguf),
        "tensors" => print_tensor_names(&gguf),
        other => {
            return Err(invalid_input(&format!("unknown command {other}")).into());
        }
    }

    Ok(())
}

fn inspect(gguf: &GgufFile) {
    println!("version: {}", gguf.version());
    println!("alignment: {}", gguf.alignment());
    println!("metadata: {}", gguf.metadata_entries().len());
    println!("tensors: {}", gguf.tensors().len());
    for tensor in gguf.tensors() {
        println!(
            "{} type={} dims={:?} offset={}",
            tensor.name(),
            tensor.type_name(),
            tensor.dimensions(),
            tensor.offset()
        );
    }
}

fn print_tensor_names(gguf: &GgufFile) {
    for tensor in gguf.tensors() {
        println!("{}", tensor.name());
    }
}

fn invalid_input(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("{message}; {USAGE}"))
}
