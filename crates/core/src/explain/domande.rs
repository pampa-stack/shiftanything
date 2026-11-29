//! The nine questions Explain asks the engine about a repository: three parts (logic, code, design
//! system) at two levels (base: not technical, advanced: technical), and three frequently asked
//! questions at the base level. They are ours and versioned (`PROMPT_VERSION`): the engine's own
//! prompts are for developers and have no base level (spec of the engine, "What the engine does not do").

use super::voce::{Level, Part, Testo};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Section(Part, Level),
    /// One of the three frequently asked questions, 1 to 3. They are written at the base level.
    Faq(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Domanda {
    pub kind: Kind,
}

/// How the answer is written. The model copies a line; the module finds its number and writes the
/// citation, so the model never has to count lines or invent a quote.
const FORMAT: &str = "\
Write 3 claims. For EVERY claim write exactly these four lines and nothing else (no introduction, no numbering):

IT: <one short sentence, written in Italian (not in English)>
EN: <the same sentence in English>
FILE: <path of one file of the repository, copied from the context>
LINE: <one line of that file, copied exactly, character by character>

Separate the claims with a blank line. Only write a claim you can support with a line of a file in the context; if you cannot, write fewer claims.";

const SOURCE: &str = "\nCite files of the program's own source code, not the licence, the continuous-integration or the build files, unless the question is about them.";

const NOTHING: &str = "\nIf the repository has no such thing, write only one line: NONE: <why, in English>";

impl Domanda {
    /// The six questions of the three parts and two levels, then the three frequently asked ones.
    pub fn all() -> Vec<Domanda> {
        let mut all: Vec<Domanda> =
            Part::ALL.iter().flat_map(|part| Level::ALL.iter().map(move |level| Domanda { kind: Kind::Section(*part, *level) })).collect();
        all.extend((1..=3).map(|n| Domanda { kind: Kind::Faq(n) }));
        all
    }

    pub fn level(&self) -> Level {
        match self.kind {
            Kind::Section(_, level) => level,
            Kind::Faq(_) => Level::Base,
        }
    }

    /// A stable name: `logic.base`, `design.advanced`, `faq.2`.
    pub fn key(&self) -> String {
        match self.kind {
            Kind::Section(part, level) => format!(
                "{}.{}",
                if part == Part::Logic {
                    "logic"
                } else if part == Part::Code {
                    "code"
                } else {
                    "design"
                },
                if level == Level::Base { "base" } else { "advanced" }
            ),
            Kind::Faq(n) => format!("faq.{n}"),
        }
    }

    /// The frequently asked question as the user reads it (the model's claims are its answer).
    pub fn faq_question(&self) -> Testo {
        let (it, en) = match self.kind {
            Kind::Faq(1) => ("A cosa serve e a chi?", "What is it for, and who is it for?"),
            Kind::Faq(2) => ("Cosa serve per usarlo?", "What do I need to use it?"),
            Kind::Faq(3) => ("Cosa legge o salva sul mio computer?", "What does it read or save on my computer?"),
            _ => ("", ""),
        };
        Testo { it: it.into(), en: en.into() }
    }

    /// The text sent to the engine. The engine searches the indexed files with it, so the first
    /// sentence is the topic.
    pub fn prompt(&self) -> String {
        let (topic, audience, nothing) = match self.kind {
            Kind::Section(Part::Logic, Level::Base) => ("What this app does and in what order, step by step (its logic).", BASE, false),
            Kind::Section(Part::Logic, Level::Advanced) => (
                "The chain of parts and steps that make this app work, with the names of the functions, modules or libraries involved (its logic).",
                ADVANCED,
                false,
            ),
            Kind::Section(Part::Code, Level::Base) => {
                ("What this app is made of, in a few big parts, and what each part is for (its code).", BASE, false)
            }
            Kind::Section(Part::Code, Level::Advanced) => {
                ("The folders, modules, main functions and dependencies of this code, and how they fit together.", ADVANCED, false)
            }
            Kind::Section(Part::Design, Level::Base) => {
                ("How this app looks to the person who uses it: colours, shapes, symbols, screens (its design system).", BASE, true)
            }
            Kind::Section(Part::Design, Level::Advanced) => {
                ("The design system of this code: colour or theme tokens, styles, components, and the files where they are defined.", ADVANCED, true)
            }
            Kind::Faq(1) => ("What this app is for and who it is for.", BASE, false),
            Kind::Faq(2) => ("What a person needs to install, run or use this app (requirements, dependencies, commands).", BASE, false),
            Kind::Faq(_) => ("Which files or folders this app reads, writes or saves on the computer.", BASE, false),
        };
        let source = if matches!(self.kind, Kind::Section(..)) { SOURCE } else { "" };
        format!("{topic}\n{audience}{source}\n\n{FORMAT}{}", if nothing { NOTHING } else { "" })
    }
}

const BASE: &str = "Explain it to a person who does not program: short sentences, plain words, no technical terms. Use only what the files of this repository say; never invent.";
const ADVANCED: &str = "Explain it to a developer: put the names of functions, types, files or libraries between backticks. Use only what the files of this repository say; never invent.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_nine_questions_with_distinct_keys_and_the_faq_ones_are_base() {
        let all = Domanda::all();
        assert_eq!(all.len(), 9);
        let keys: std::collections::HashSet<String> = all.iter().map(Domanda::key).collect();
        assert_eq!(keys.len(), 9);
        assert!(all.iter().filter(|d| matches!(d.kind, Kind::Faq(_))).all(|d| d.level() == Level::Base));
        assert!(all.iter().filter(|d| matches!(d.kind, Kind::Faq(_))).all(|d| !d.faq_question().it.is_empty() && !d.faq_question().en.is_empty()));
    }

    #[test]
    fn only_the_design_system_may_answer_that_there_is_nothing() {
        for question in Domanda::all() {
            let asks_for_none = question.prompt().contains("NONE:");
            assert_eq!(asks_for_none, matches!(question.kind, Kind::Section(Part::Design, _)), "{}", question.key());
        }
    }

    #[test]
    fn the_prompts_do_not_spell_out_the_product_name() {
        for question in Domanda::all() {
            assert!(!question.prompt().contains(super::super::NAME), "{}", question.key());
        }
    }
}
