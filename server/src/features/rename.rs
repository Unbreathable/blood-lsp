use std::collections::HashMap;

use tower_lsp::lsp_types::{Position, PrepareRenameResponse, TextEdit, Url, WorkspaceEdit};

use crate::features::navigation::provide_references;
use crate::parser::{is_keyword, is_scalar_type};
use crate::text::word_at_offset;
use crate::workspace::{DocumentState, Workspace};

pub fn prepare_rename(doc: &DocumentState, pos: Position) -> Option<PrepareRenameResponse> {
    let offset = doc.parsed.line_index.position_to_offset(&doc.text, pos);
    let (word, start, end) = word_at_offset(&doc.text, offset)?;

    if is_keyword(&word)
        || is_scalar_type(&word)
        || matches!(word.as_str(), "std" | "true" | "false" | "self")
    {
        return None;
    }

    let range = doc.parsed.range_for(&doc.text, start, end);
    Some(PrepareRenameResponse::RangeWithPlaceholder {
        range,
        placeholder: word,
    })
}

pub fn provide_rename(
    workspace: &Workspace,
    doc: &DocumentState,
    pos: Position,
    new_name: &str,
) -> Option<WorkspaceEdit> {
    if new_name.is_empty() || is_keyword(new_name) {
        return None;
    }
    let valid_ident = new_name.starts_with("r#")
        || (new_name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && new_name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_'));
    if !valid_ident {
        return None;
    }

    let refs = provide_references(workspace, doc, pos, true);
    if refs.is_empty() {
        return None;
    }

    let mut changes: HashMap<Url, Vec<TextEdit>> = HashMap::new();
    for loc in refs {
        changes.entry(loc.uri).or_default().push(TextEdit {
            range: loc.range,
            new_text: new_name.to_string(),
        });
    }

    Some(WorkspaceEdit {
        changes: Some(changes),
        document_changes: None,
        change_annotations: None,
    })
}
