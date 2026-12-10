//! One-line prompts for wf work (stdin or piped input in tests).

use crate::log::Res;

pub trait Prompter {
    fn say(&mut self, line: &str);
    /// One question; trimmed answer. EOF before any byte is `StopKind::Eof`.
    fn ask(&mut self, prompt: &str) -> AskResult;
}

pub enum AskResult {
    Answer(String),
    Eof,
}

pub struct StdinPrompt;

impl Prompter for StdinPrompt {
    fn say(&mut self, line: &str) {
        println!("{line}");
    }

    fn ask(&mut self, prompt: &str) -> AskResult {
        use std::io::{self, BufRead, Write};
        print!("{prompt}");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match io::stdin().lock().read_line(&mut line) {
            Ok(0) => AskResult::Eof,
            Ok(_) => AskResult::Answer(line.trim_end_matches(['\r', '\n']).to_string()),
            Err(_) => AskResult::Eof,
        }
    }
}

pub struct VecPrompt {
    lines: Vec<String>,
    i: usize,
    pub out: Vec<String>,
}

impl VecPrompt {
    pub fn new(lines: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            lines: lines.into_iter().map(|s| s.into()).collect(),
            i: 0,
            out: Vec::new(),
        }
    }
}

impl Prompter for VecPrompt {
    fn say(&mut self, line: &str) {
        self.out.push(format!("wf: {line}"));
    }

    fn ask(&mut self, prompt: &str) -> AskResult {
        if self.i >= self.lines.len() {
            return AskResult::Eof;
        }
        let ans = self.lines[self.i].clone();
        self.i += 1;
        self.out.push(format!("{prompt}{ans}"));
        AskResult::Answer(ans)
    }
}

pub fn yes_no(s: &str) -> Option<bool> {
    match s.trim().to_lowercase().as_str() {
        "yes" | "y" => Some(true),
        "no" | "n" => Some(false),
        _ => None,
    }
}

pub fn need_yes_no(p: &mut (impl Prompter + ?Sized), prompt: &str) -> Res<Option<bool>> {
    loop {
        match p.ask(prompt) {
            AskResult::Eof => return Ok(None),
            AskResult::Answer(a) => {
                if a.eq_ignore_ascii_case("stop") {
                    return Ok(None);
                }
                if let Some(b) = yes_no(&a) {
                    return Ok(Some(b));
                }
                p.say("Please type yes or no.");
            }
        }
    }
}