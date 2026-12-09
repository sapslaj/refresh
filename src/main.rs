use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};

use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short = 'n', long = "interval", default_value = "2s")]
    interval: humantime::Duration,

    #[arg(long = "ordered-stdout-stderr", default_value_t = false)]
    ordered_stdout_stderr: bool,

    #[arg(
        trailing_var_arg = true,
        num_args = 1..,
        value_name = "COMMAND",
    )]
    cmd: Vec<String>,
}

fn main() {
    let args = Args::parse();

    print!("\x1b[2J\x1b[H");
    io::stdout().flush().unwrap();
    loop {
        let program = args
            .cmd
            .first()
            .expect("command must be given. see --help for more info.");

        if args.ordered_stdout_stderr {
            let mut child = match Command::new(program)
                .args(args.cmd[1..].to_vec())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(child) => child,
                Err(err) => {
                    print!("\x1b[2J\x1b[H");
                    io::stdout().flush().unwrap();
                    println!("err: {}", err);
                    thread::sleep(*args.interval);
                    continue;
                }
            };

            let stdout = child.stdout.take().unwrap();
            let stderr = child.stderr.take().unwrap();

            let output_lines = Arc::new(Mutex::new(Vec::new()));
            let output_lines_stdout = Arc::clone(&output_lines);
            let output_lines_stderr = Arc::clone(&output_lines);

            let stdout_thread = thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines() {
                    if let Ok(line) = line {
                        output_lines_stdout.lock().unwrap().push(line + "\n");
                    }
                }
            });

            let stderr_thread = thread::spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines() {
                    if let Ok(line) = line {
                        output_lines_stderr.lock().unwrap().push(line + "\n");
                    }
                }
            });

            stdout_thread.join().unwrap();
            stderr_thread.join().unwrap();

            let _ = child.wait();

            print!("\x1b[2J\x1b[H");
            io::stdout().flush().unwrap();

            let lines = output_lines.lock().unwrap();
            for line in lines.iter() {
                print!("{}", line);
            }
        } else {
            let output = Command::new(program).args(args.cmd[1..].to_vec()).output();

            match output {
                Ok(output) => {
                    print!("\x1b[2J\x1b[H");
                    io::stdout().flush().unwrap();
                    print!("{}", String::from_utf8_lossy(&output.stdout));
                    if !output.stderr.is_empty() {
                        eprint!("{}", String::from_utf8_lossy(&output.stderr));
                    }
                }
                Err(err) => println!("err: {}", err),
            }
        }

        thread::sleep(*args.interval);
    }
}
