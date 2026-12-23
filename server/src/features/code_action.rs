use std::collections::HashMap;

use tower_lsp::lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, CodeActionParams, Position, Range, TextEdit,
    WorkspaceEdit,
};

use crate::parser::DeclKind;
use crate::workspace::DocumentState;

/// Provide Blood-idiomatic quick fixes and refactoring code actions:
/// - Fix `let mut x` -> `let x` (Blood Law #1: `let` is mutable by default)
/// - Fix `.len` -> `.len()` (Blood Law #2: length is a method)
/// - Fix `::` -> `.` (Blood Law #5: dot-qualified paths, never `::`)
/// - Remove `@derive(Clone)` (`.clone()` is built-in in Blood)
/// - Generate a `test "..."` block for the function under the cursor
pub fn provide_code_actions(
    doc: &DocumentState,
    params: &CodeActionParams,
) -> Vec<CodeActionOrCommand> {
    let mut actions = Vec::new();
    let range = params.range;

    let start_line = range.start.line as usize;
    let end_line = range.end.line as usize;

    for line_idx in start_line..=end_line {
        let Some(line_start) = doc.parsed.line_index.line_start(line_idx) else {
            continue;
        };
        let line_end = doc
            .parsed
            .line_index
            .line_start(line_idx + 1)
            .unwrap_or(doc.text.len());
        let line_text = &doc.text[line_start..line_end];

        // 1. `let mut ` -> `let `
        if let Some(col) = line_text.find("let mut ") {
            let edit_range = doc.parsed.range_for(
                &doc.text,
                line_start + col,
                line_start + col + "let mut ".len(),
            );
            actions.push(quick_fix(
                "Remove redundant `mut` (`let` is mutable by default in Blood)",
                doc,
                edit_range,
                "let ".to_string(),
                params.context.diagnostics.clone(),
            ));
        }

        // 2. `.len` without `()` -> `.len()`
        if let Some(col) = find_bare_dot_len(line_text) {
            let edit_range =
                doc.parsed
                    .range_for(&doc.text, line_start + col, line_start + col + ".len".len());
            actions.push(quick_fix(
                "Replace `.len` with `.len()`",
                doc,
                edit_range,
                ".len()".to_string(),
                params.context.diagnostics.clone(),
            ));
        }

        // 3. `::` path separator -> `.`
        if let Some(col) = line_text.find("::") {
            let edit_range =
                doc.parsed
                    .range_for(&doc.text, line_start + col, line_start + col + 2);
            actions.push(quick_fix(
                "Replace `::` with Blood dot path `.`",
                doc,
                edit_range,
                ".".to_string(),
                params.context.diagnostics.clone(),
            ));
        }

        // 4. `@derive(...Clone...)` warning fix
        if line_text.contains("@derive(") && line_text.contains("Clone") {
            let fixed = line_text
                .replace(", Clone", "")
                .replace("Clone, ", "")
                .replace("@derive(Clone)", "");
            if fixed != line_text {
                let edit_range = doc.parsed.range_for(
                    &doc.text,
                    line_start,
                    line_start + line_text.trim_end_matches('\n').len(),
                );
                actions.push(quick_fix(
                    "Remove `Clone` from `@derive` (`.clone()` is built-in in Blood)",
                    doc,
                    edit_range,
                    fixed.trim_end_matches('\n').to_string(),
                    params.context.diagnostics.clone(),
                ));
            }
        }
    }

    // 5. Generate unit test stub for enclosing function
    let cursor_offset = doc
        .parsed
        .line_index
        .position_to_offset(&doc.text, range.start);
    if let Some(fn_decl) = doc.parsed.enclosing_fn(cursor_offset) {
        if fn_decl.kind == DeclKind::Function && fn_decl.name != "main" {
            let already_has_test = doc
                .parsed
                .decls
                .iter()
                .any(|d| d.kind == DeclKind::Test && d.name.contains(&fn_decl.name));
            if !already_has_test {
                let insert_pos = doc
                    .parsed
                    .line_index
                    .offset_to_position(&doc.text, doc.text.len());
                let insert_range = Range::new(insert_pos, insert_pos);
                let stub = format!(
                    "\ntest \"{name}\" {{\n    // TODO: call `{name}` and assert expected result\n    assert true\n}}\n",
                    name = fn_decl.name
                );
                let mut changes = HashMap::new();
                changes.insert(
                    doc.uri.clone(),
                    vec![TextEdit {
                        range: insert_range,
                        new_text: stub,
                    }],
                );
                actions.push(CodeActionOrCommand::CodeAction(CodeAction {
                    title: format!("Generate `test \"{}\"` block", fn_decl.name),
                    kind: Some(CodeActionKind::REFACTOR),
                    edit: Some(WorkspaceEdit {
                        changes: Some(changes),
                        ..Default::default()
                    }),
                    ..Default::default()
                }));
            }
        }
    }

    // 6. Refactor: Wrap selection in `provide { std.sys.Host } { ... }`
    if range.start != range.end {
        let sel_start = doc
            .parsed
            .line_index
            .position_to_offset(&doc.text, range.start);
        let sel_end = doc
            .parsed
            .line_index
            .position_to_offset(&doc.text, range.end);
        if sel_end > sel_start && sel_end <= doc.text.len() {
            let selected = &doc.text[sel_start..sel_end];
            let wrapped = format!(
                "provide {{ std.sys.Host }} {{\n    {}\n}}",
                selected.replace('\n', "\n    ")
            );
            let mut changes = HashMap::new();
            changes.insert(
                doc.uri.clone(),
                vec![TextEdit {
                    range: Range::new(
                        Position::new(range.start.line, range.start.character),
                        Position::new(range.end.line, range.end.character),
                    ),
                    new_text: wrapped,
                }],
            );
            actions.push(CodeActionOrCommand::CodeAction(CodeAction {
                title: "Wrap selection in `provide { std.sys.Host } { ... }`".to_string(),
                kind: Some(CodeActionKind::REFACTOR_REWRITE),
                edit: Some(WorkspaceEdit {
                    changes: Some(changes),
                    ..Default::default()
                }),
                ..Default::default()
            }));
        }
    }

    actions
}

fn quick_fix(
    title: &str,
    doc: &DocumentState,
    range: Range,
    new_text: String,
    diagnostics: Vec<tower_lsp::lsp_types::Diagnostic>,
) -> CodeActionOrCommand {
    let mut changes = HashMap::new();
    changes.insert(doc.uri.clone(), vec![TextEdit { range, new_text }]);
    CodeActionOrCommand::CodeAction(CodeAction {
        title: title.to_string(),
        kind: Some(CodeActionKind::QUICKFIX),
        diagnostics: if diagnostics.is_empty() {
            None
        } else {
            Some(diagnostics)
        },
        edit: Some(WorkspaceEdit {
            changes: Some(changes),
            ..Default::default()
        }),
        is_preferred: Some(true),
        ..Default::default()
    })
}

fn find_bare_dot_len(line: &str) -> Option<usize> {
    let mut search_from = 0;
    while let Some(rel) = line[search_from..].find(".len") {
        let idx = search_from + rel;
        let after = idx + 4;
        let next = line.as_bytes().get(after).copied();
        let is_ident_cont = next.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_');
        if !is_ident_cont && next != Some(b'(') {
            return Some(idx);
        }
        search_from = after;
    }
    None
}
