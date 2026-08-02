use std::env;
use std::fs;
use std::process;
use std::error::Error;
use minigrep::search;


struct Config {
    query: String,
    filepath: String
}

impl Config {

    // fn new(args: &Vec<String>) -> Config {
    //     if args.len() < 3 {
    //         panic!("Not enough arguments");
    //     }
    //
    //     let query = args[1].clone();
    //     let filepath = args[2].clone();
    //
    //     Config { query, filepath }
    // }

    fn build(args: &Vec<String>) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough arguments");
        }

        let query = args[1].clone();
        let filepath = args[2].clone();

        Ok(Config { query, filepath })
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.filepath)?;
    for line in search(&config.query, &contents) {
        println!("{line}");
    }
    Ok(())
}

fn main() {

    // collect inputs
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("------------------------------------------------");
    println!("Searching for '{}' in '{}'", config.query, config.filepath);
    println!("------------------------------------------------");

    // run minigrep
    if let Err(e) = run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}
