//! workstation: the Workshop guided CLI (product name D168 / t885u). One page per piece of work.
//! The log (pages/<page>/log.jsonl) is the only truth; every other page file is a view
//! printed from it. People and models never edit page files; they run workstation.

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = workstation::run(&raw) {
        let code = workstation::exit_code_for(&e);
        eprintln!("workstation: {e}");
        std::process::exit(code);
    }
}
