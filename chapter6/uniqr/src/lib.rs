use clap::{App, Arg};
use std::{
    error::Error,
    fs::File,
    io::{self, BufRead, BufReader, Write},
};
type MyResult<T> = Result<T, Box<dyn Error>>;
#[derive(Debug)]
pub struct Config {
    in_file: String,
    out_file: Option<String>,
    count: bool,
}

pub fn get_args() -> MyResult<Config> {
    let matches = App::new("uniqr")
        .version("0.1.0")
        .author("Ken Youens-Clark <kyclark@gmail.com>")
        .about("Rust uniq")
        .arg(
            Arg::with_name("in_file")
            .value_name("IN_FILE")
            .help("Input file")
            .default_value("-"),
        )
        .arg(
            Arg::with_name("out_file")
            .value_name("OUT_FILE")
            .help("Output file")
            .required(false),
        )
        .arg(
            Arg::with_name("count")
            .short("c")
            .long("count")
            .help("Show counts")
            .takes_value(false),
        )
        .get_matches();

    let in_file = matches.value_of_lossy("in_file").unwrap();
    let out_file = matches.value_of_lossy("out_file");
    let count = matches.is_present("count");

    Ok(Config {
        in_file: in_file.to_string(),
        out_file: out_file.map(|cow| cow.into_owned()),
        count: count,
    })
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _
        => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

pub fn run(config: Config) -> MyResult<()> {
    let mut file = open(&config.in_file)
        .map_err(|e| format!("{}: {}", config.in_file, e))?;
    let mut out_file: Option<File> = None;
    if let Some(out_file_name) = config.out_file {
        out_file = Some(File::create(&out_file_name)
            .map_err(|e| format!("{:?}: {}", out_file_name, e))?);
    }
    let mut line = String::new();
    let mut result: Vec<(i32, String)> = Vec::new();
    let mut previous_line = String::new();
    let mut tmp_count = 0;
    loop {
        let bytes = file.read_line(&mut line)?;
        if bytes == 0 {
            if !previous_line.is_empty() {
                result.push((tmp_count, String::from(previous_line)));
            }
            break;
        }

        if previous_line.is_empty() {
            previous_line = line.clone();
        } else if line.trim_end() != previous_line.trim_end() {
            result.push((tmp_count, String::from(previous_line)));
            tmp_count = 0;
            previous_line = line.clone();
        }

        tmp_count += 1;

        line.clear();
    }

    for x in &result {
        if config.count {
            match out_file {
                Some(ref mut f) => write!(f, "{:>4} {}", x.0, x.1)?,
                None            => print!("{:>4} {}", x.0, x.1)
            }
        } else {
            match out_file {
                Some(ref mut f) => write!(f, "{}", x.1)?,
                None            => print!("{}", x.1)
            }
        }
    }

    Ok(())
}

