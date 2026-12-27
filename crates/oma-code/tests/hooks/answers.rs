// Stands for oma-code: writes down what it is asked and always has the same answer.
use std::{
    env,
    fs::OpenOptions,
    io::{Read, Write},
};

fn main() -> std::io::Result<()> {
    let mut question = String::new();
    std::io::stdin().read_to_string(&mut question)?;
    let args: Vec<String> = env::args().skip(1).collect();
    let mut log = OpenOptions::new()
        .append(true)
        .create(true)
        .open(env::var_os("ASKED_LOG").expect("missing test log"))?;
    writeln!(log, "{args:?} {}", question.trim())?;
    println!(
        "{}",
        r#"{"status":"complete","result":[{"path":"cart.ts","line":4,"column":3,"severity":"error","code":"2322","message":"Type 'string' is not assignable to type 'number'."}]}"#
    );
    Ok(())
}
