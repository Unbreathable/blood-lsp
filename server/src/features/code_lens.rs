use serde_json::json;
use tower_lsp::lsp_types::{CodeLens, Command};

use crate::parser::DeclKind;
use crate::workspace::DocumentState;

/// Provide runnable CodeLenses above `test "..."` blocks and `pub fn main(...)` entry points.
pub fn provide_code_lenses(doc: &DocumentState) -> Vec<CodeLens> {
    let mut lenses = Vec::new();
    let file_path = doc
        .uri
        .to_file_path()
        .ok()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| doc.uri.to_string());

    for decl in &doc.parsed.decls {
        match decl.kind {
            DeclKind::Test => {
                let range = doc.parsed.range_for(&doc.text, decl.start, decl.name_end);
                lenses.push(CodeLens {
                    range,
                    command: Some(Command {
                        title: format!("▶ Run Test \"{}\"", decl.name),
                        command: "blood.runTest".to_string(),
                        arguments: Some(vec![json!(decl.name), json!(file_path)]),
                    }),
                    data: None,
                });
            }
            DeclKind::Function if decl.name == "main" => {
                let range = doc.parsed.range_for(&doc.text, decl.start, decl.name_end);
                lenses.push(CodeLens {
                    range,
                    command: Some(Command {
                        title: "▶ Run".to_string(),
                        command: "blood.runEntry".to_string(),
                        arguments: Some(vec![json!(file_path)]),
                    }),
                    data: None,
                });
                lenses.push(CodeLens {
                    range,
                    command: Some(Command {
                        title: "Check".to_string(),
                        command: "blood.checkPackage".to_string(),
                        arguments: Some(vec![json!(file_path)]),
                    }),
                    data: None,
                });
            }
            _ => {}
        }
    }

    lenses
}
