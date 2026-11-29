//! The engine's answer to one question: blocks of `IT:`, `EN:`, `FILE:`, `LINE:` and, for the design
//! system, `NONE:`. A small model does not follow a format to the letter, so this reader tolerates
//! bullets, numbering and `**bold**` around a key, and keeps what is left over as a reason, never as text.

/// One claim the model wrote, not yet checked against the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidata {
    pub it: String,
    pub en: String,
    pub file: String,
    pub line: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Risposta {
    pub candidate: Vec<Candidata>,
    /// Blocks that were not complete, with what was missing.
    pub scartate: Vec<String>,
    /// The model said there is nothing to explain (`NONE: reason`).
    pub none: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Key {
    It,
    En,
    File,
    Line,
    None,
}

/// Removes `<think>…</think>` blocks (some models write their reasoning inline).
fn without_thinking(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<think>") {
        out.push_str(&rest[..start]);
        match rest[start..].find("</think>") {
            Some(end) => rest = &rest[start + end + "</think>".len()..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

fn split_key(line: &str) -> Option<(Key, String)> {
    let mut rest = line.trim().trim_start_matches(['-', '*', '•', '>', '#', ' ', '\t']);
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && rest[digits..].starts_with(['.', ')']) {
        rest = rest[digits + 1..].trim_start_matches([' ', '\t', '*']);
    }
    let rest = rest.trim_start_matches('*');
    for (name, key) in [("IT", Key::It), ("EN", Key::En), ("FILE", Key::File), ("LINE", Key::Line), ("NONE", Key::None)] {
        let Some(head) = rest.get(..name.len()) else { continue };
        if !head.eq_ignore_ascii_case(name) {
            continue;
        }
        let after = rest[name.len()..].trim_start_matches('*');
        if let Some(value) = after.strip_prefix(':').or_else(|| after.strip_prefix('：')) {
            return Some((key, value.trim().trim_start_matches('*').trim().to_string()));
        }
    }
    None
}

#[derive(Default)]
struct Block {
    it: Option<String>,
    en: Option<String>,
    file: Option<String>,
    line: Option<String>,
    duplicate: bool,
}

impl Block {
    fn is_empty(&self) -> bool {
        self.it.is_none() && self.en.is_none() && self.file.is_none() && self.line.is_none()
    }

    fn set(&mut self, key: Key, value: String) {
        let slot = match key {
            Key::It => &mut self.it,
            Key::En => &mut self.en,
            Key::File => &mut self.file,
            Key::Line | Key::None => &mut self.line,
        };
        if slot.is_some() {
            self.duplicate = true;
        }
        *slot = Some(value);
    }
}

fn close(block: Block, into: &mut Risposta) {
    if block.is_empty() {
        return;
    }
    let missing: Vec<&str> = [("IT", &block.it), ("EN", &block.en), ("FILE", &block.file), ("LINE", &block.line)]
        .into_iter()
        .filter(|(_, value)| value.as_deref().is_none_or(str::is_empty))
        .map(|(name, _)| name)
        .collect();
    if block.duplicate {
        into.scartate.push("block with a repeated field".into());
    } else if !missing.is_empty() {
        into.scartate.push(format!("block without {}", missing.join(", ")));
    } else if let (Some(it), Some(en), Some(file), Some(line)) = (block.it, block.en, block.file, block.line) {
        into.candidate.push(Candidata { it, en, file, line });
    }
}

/// Reads an answer. A new `IT:` starts a new block.
pub fn leggi(text: &str) -> Risposta {
    let text = without_thinking(text);
    let mut out = Risposta::default();
    let mut block = Block::default();
    for line in text.lines() {
        match split_key(line) {
            Some((Key::None, reason)) => {
                if out.none.is_none() {
                    out.none = Some(reason);
                }
            }
            Some((Key::It, value)) => {
                close(std::mem::take(&mut block), &mut out);
                block.set(Key::It, value);
            }
            Some((key, value)) => block.set(key, value),
            None => {}
        }
    }
    close(block, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_blocks_become_candidates_and_markdown_around_the_keys_is_tolerated() {
        let answer = "IT: Mostra i byte.\nEN: It shows bytes.\nFILE: src/main.rs\nLINE: fn main() {\n\n\
                      - **IT:** Secondo.\n- **EN:** Second.\n- **FILE:** `src/lib.rs`\n- **LINE:** pub struct Printer {\n";
        let read = leggi(answer);
        assert_eq!(read.candidate.len(), 2);
        assert_eq!(
            read.candidate[0],
            Candidata { it: "Mostra i byte.".into(), en: "It shows bytes.".into(), file: "src/main.rs".into(), line: "fn main() {".into() }
        );
        assert_eq!(read.candidate[1].file, "`src/lib.rs`", "the reader keeps the value as written; the citation step unwraps it");
        assert!(read.scartate.is_empty());
    }

    #[test]
    fn an_incomplete_or_repeated_block_is_kept_as_a_reason_and_never_as_a_claim() {
        let read = leggi(
            "IT: Solo italiano.\nEN: Only this.\nFILE: a.rs\n\nIT: Ok.\nEN: Ok.\nFILE: b.rs\nLINE: let x = 1;\n\nIT: c\nEN: d\nFILE: e.rs\nFILE: f.rs\nLINE: g",
        );
        assert_eq!(read.candidate.len(), 1);
        assert_eq!(read.candidate[0].file, "b.rs");
        assert_eq!(read.scartate, vec!["block without LINE".to_string(), "block with a repeated field".to_string()]);
    }

    #[test]
    fn a_value_with_a_colon_keeps_the_rest_of_the_line() {
        let read = leggi("IT: a\nEN: b\nFILE: src/x.rs\nLINE: let url = \"a:b\"; // c: d");
        assert_eq!(read.candidate[0].line, "let url = \"a:b\"; // c: d");
    }

    #[test]
    fn none_is_read_for_the_design_system_and_thinking_is_dropped() {
        let read = leggi("<think>IT: x\nEN: y\nFILE: z\nLINE: w</think>\nNONE: no theme or colour file in the context");
        assert!(read.candidate.is_empty());
        assert_eq!(read.none.as_deref(), Some("no theme or colour file in the context"));
    }

    #[test]
    fn prose_without_keys_gives_nothing() {
        assert_eq!(leggi("Hexyl is a hex viewer. It prints bytes."), Risposta::default());
    }
}
