use tower_lsp::lsp_types::{InlayHint, InlayHintKind, InlayHintLabel, Range};

use crate::parser::DeclKind;
use crate::workspace::{DocumentState, Workspace};

#[derive(Debug, Clone)]
pub struct InlayHintSettings {
    pub type_hints: bool,
    pub parameter_hints: bool,
}

impl Default for InlayHintSettings {
    fn default() -> Self {
        Self {
            type_hints: true,
            parameter_hints: true,
        }
    }
}

pub fn provide_inlay_hints(
    workspace: &Workspace,
    doc: &DocumentState,
    visible_range: Range,
    settings: &InlayHintSettings,
) -> Vec<InlayHint> {
    let mut hints = Vec::new();
    let range_start = doc
        .parsed
        .line_index
        .position_to_offset(&doc.text, visible_range.start);
    let range_end = doc
        .parsed
        .line_index
        .position_to_offset(&doc.text, visible_range.end);

    // 1. Inferred type hints for unannotated `let x = ...`
    if settings.type_hints {
        for local in &doc.parsed.locals {
            if local.explicit_type.is_some() {
                continue;
            }
            if local.name_end < range_start || local.name_start > range_end {
                continue;
            }
            if let Some(inferred) = workspace.infer_expr_type(doc, &local.name, local.end) {
                if inferred.contains('_') {
                    continue;
                }
                let pos = doc
                    .parsed
                    .line_index
                    .offset_to_position(&doc.text, local.name_end);
                hints.push(InlayHint {
                    position: pos,
                    label: InlayHintLabel::String(format!(": {inferred}")),
                    kind: Some(InlayHintKind::TYPE),
                    text_edits: None,
                    tooltip: None,
                    padding_left: Some(false),
                    padding_right: Some(false),
                    data: None,
                });
            }
        }
    }

    // 2. Parameter name hints at call sites (when argument isn't identical to parameter name)
    if settings.parameter_hints {
        for call in &doc.parsed.calls {
            if call.end < range_start || call.start > range_end {
                continue;
            }
            if call.args.is_empty() {
                continue;
            }
            let Some((_, decl)) = workspace
                .find_decls_by_name(&call.callee, Some(&doc.uri))
                .into_iter()
                .find(|(_, d)| matches!(d.kind, DeclKind::Function | DeclKind::Method))
            else {
                continue;
            };

            let skip = usize::from(call.receiver.is_some() && decl.kind == DeclKind::Method);
            for (arg, param) in call.args.iter().zip(decl.params.iter().skip(skip)) {
                let arg_clean = arg
                    .text
                    .trim_start_matches("mut ")
                    .trim_start_matches("move ")
                    .trim();
                // Avoid noisy hint when argument variable already matches parameter name
                if arg_clean == param.name || param.name == "_" {
                    continue;
                }
                let pos = doc
                    .parsed
                    .line_index
                    .offset_to_position(&doc.text, arg.start);
                let label = match param.modifier.as_deref() {
                    Some("mut") if !arg.has_mut => format!("mut {}: ", param.name),
                    Some("move") if !arg.has_move => format!("move {}: ", param.name),
                    _ => format!("{}: ", param.name),
                };
                hints.push(InlayHint {
                    position: pos,
                    label: InlayHintLabel::String(label),
                    kind: Some(InlayHintKind::PARAMETER),
                    text_edits: None,
                    tooltip: None,
                    padding_left: Some(false),
                    padding_right: Some(false),
                    data: None,
                });
            }
        }
    }

    hints.sort_by_key(|h| (h.position.line, h.position.character));
    hints
}
