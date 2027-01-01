#[allow(dead_code)]
#[path = "../src/zygisk/process_filter.rs"]
mod process_filter;

use std::io::Read;

fn main() {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: validate-zygisk-processes CONFIG");
        std::process::exit(2);
    };

    let file = match std::fs::File::open(&path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("unable to read process configuration: {error}");
            std::process::exit(1);
        }
    };
    let mut contents = String::new();
    if let Err(error) = file
        .take((process_filter::MAX_CONFIG_BYTES + 1) as u64)
        .read_to_string(&mut contents)
    {
        eprintln!("process configuration is not valid UTF-8: {error}");
        std::process::exit(1);
    }

    if let Err(error) = process_filter::ZygiskProcessFilter::parse(&contents) {
        eprintln!("invalid process configuration: {error}");
        std::process::exit(1);
    }
}
