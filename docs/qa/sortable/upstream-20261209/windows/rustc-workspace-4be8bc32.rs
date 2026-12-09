use std::{env, process::{Command, exit}};
fn main() {
    let mut args = env::args_os().skip(1);
    let program = args.next().expect("compiler argument missing");
    let status = Command::new(program).args(args).status().expect("compiler launch failed");
    exit(status.code().unwrap_or(1));
}
