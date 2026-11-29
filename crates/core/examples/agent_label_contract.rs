//! One line per catalog app with the label Rust gives its agent control: `id<TAB>none|mcp|community <stars> <licence>|cli|api|-`.
//! `tools/verify_agent_labels.py` compares it with the Python rule, so the three places that show labels agree.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use artcraft_launcher_core::agent_control::{AgentControl, Label, best_label};

fn main() {
    for app in artcraft_launcher_core::curated::apps() {
        let label = match app.agent_control() {
            AgentControl::Unchecked => "unchecked".to_owned(),
            AgentControl::NoneFound(_) => "none".to_owned(),
            AgentControl::Found(entries) => match best_label(entries).map(|(_, label)| label) {
                None => "-".to_owned(),
                Some(Label::Mcp) => "mcp".to_owned(),
                Some(Label::Cli) => "cli".to_owned(),
                Some(Label::Api) => "api".to_owned(),
                Some(Label::CommunityMcp { stars, license }) => format!("community {stars} {}", license.unwrap_or("-")),
            },
        };
        println!("{}\t{label}", app.id);
    }
}
