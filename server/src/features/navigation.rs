use tower_lsp::lsp_types::{
    DocumentHighlight, DocumentHighlightKind, DocumentSymbol, FoldingRange, Location, Position,
    SymbolInformation, SymbolKind,
};

use crate::parser::DeclKind;
use crate::text::{dot_prefix_before_offset, word_at_offset};
use crate::workspace::{DocumentState, Workspace};

/// Local go-to-definition fallback (used when upstream `blood lsp` returns null or is disabled).
pub fn provide_local_definition(
    workspace: &Workspace,
    doc: &DocumentState,
    pos: Position,
) -> Option<Location> {
    let offset = doc.parsed.line_index.position_to_offset(&doc.text, pos);
    let (word, w_start, w_end) = word_at_offset(&doc.text, offset)?;

    // 1. Member field / method / variant definition (`p.x`, `Shape.Line`, `p.norm()`)
    if let Some((receiver, _)) = dot_prefix_before_offset(&doc.text, w_end) {
        if !receiver.is_empty() {
            // Static enum variant or associated function
            if let Some((type_uri, type_decl)) = workspace.find_type_decl(&receiver) {
                if let Some(type_doc) = workspace.get(&type_uri) {
                    if let Some(variant) = type_decl.variants.iter().find(|v| v.name == word) {
                        return Some(Location::new(
                            type_uri,
                            type_doc
                                .parsed
                                .range_for(&type_doc.text, variant.start, variant.end),
                        ));
                    }
                }
            }
            // Instance field or method
            if let Some(rec_ty) = workspace.infer_expr_type(doc, &receiver, w_start) {
                if let Some((type_uri, type_decl)) = workspace.find_type_decl(&rec_ty) {
                    if let Some(type_doc) = workspace.get(&type_uri) {
                        if let Some(field) = type_decl.fields.iter().find(|f| f.name == word) {
                            return Some(Location::new(
                                type_uri,
                                type_doc
                                    .parsed
                                    .range_for(&type_doc.text, field.start, field.end),
                            ));
                        }
                    }
                    if let Some((m_uri, m)) = workspace
                        .find_methods_for_type(&type_decl.name)
                        .into_iter()
                        .find(|(_, m)| m.name == word)
                    {
                        if let Some(m_doc) = workspace.get(&m_uri) {
                            return Some(Location::new(
                                m_uri,
                                m_doc
                                    .parsed
                                    .range_for(&m_doc.text, m.name_start, m.name_end),
                            ));
                        }
                    }
                }
            }
        }
    }

    // 2. Local variable definition
    if let Some(local) = doc.parsed.find_local_at(&word, offset) {
        return Some(Location::new(
            doc.uri.clone(),
            doc.parsed
                .range_for(&doc.text, local.name_start, local.name_end),
        ));
    }

    // 3. Enclosing function parameter definition
    if let Some(enclosing) = doc.parsed.enclosing_fn(offset) {
        if let Some(param) = enclosing.params.iter().find(|p| p.name == word) {
            return Some(Location::new(
                doc.uri.clone(),
                doc.parsed.range_for(&doc.text, param.start, param.end),
            ));
        }
    }

    // 4. Workspace top-level / method declaration
    if let Some((decl_uri, decl)) = workspace.find_decls_by_name(&word, Some(&doc.uri)).first() {
        if let Some(target_doc) = workspace.get(decl_uri) {
            return Some(Location::new(
                decl_uri.clone(),
                target_doc
                    .parsed
                    .range_for(&target_doc.text, decl.name_start, decl.name_end),
            ));
        }
    }

    None
}

/// Workspace-wide `textDocument/references` across all indexed `.blood` files.
pub fn provide_references(
    workspace: &Workspace,
    doc: &DocumentState,
    pos: Position,
    include_declaration: bool,
) -> Vec<Location> {
    let offset = doc.parsed.line_index.position_to_offset(&doc.text, pos);
    let Some((word, _, _)) = word_at_offset(&doc.text, offset) else {
        return Vec::new();
    };

    // Determine if symbol is a local binding or parameter (scoped to enclosing function/block)
    let local_scope = doc
        .parsed
        .find_local_at(&word, offset)
        .map(|l| (l.scope_start, l.scope_end, l.name_start, l.name_end))
        .or_else(|| {
            doc.parsed.enclosing_fn(offset).and_then(|f| {
                f.params
                    .iter()
                    .find(|p| p.name == word)
                    .map(|p| (f.start, f.end, p.start, p.end))
            })
        });

    let mut locs = Vec::new();

    if let Some((scope_start, scope_end, decl_start, decl_end)) = local_scope {
        for occ in &doc.parsed.occurrences {
            if occ.name == word
                && !occ.is_member
                && occ.start >= scope_start
                && occ.end <= scope_end
            {
                if !include_declaration && occ.start >= decl_start && occ.end <= decl_end {
                    continue;
                }
                locs.push(Location::new(
                    doc.uri.clone(),
                    doc.parsed.range_for(&doc.text, occ.start, occ.end),
                ));
            }
        }
        return locs;
    }

    // Otherwise search across the entire workspace
    let decl_spans: Vec<(tower_lsp::lsp_types::Url, usize, usize)> = workspace
        .find_decls_by_name(&word, Some(&doc.uri))
        .into_iter()
        .map(|(u, d)| (u, d.name_start, d.name_end))
        .collect();

    for entry in workspace.docs.iter() {
        let uri = entry.key();
        let dstate = entry.value();
        for occ in &dstate.parsed.occurrences {
            if occ.name != word {
                continue;
            }
            if !include_declaration
                && decl_spans
                    .iter()
                    .any(|(u, s, e)| u == uri && occ.start == *s && occ.end == *e)
            {
                continue;
            }
            locs.push(Location::new(
                uri.clone(),
                dstate.parsed.range_for(&dstate.text, occ.start, occ.end),
            ));
        }
    }

    locs.sort_by(|a, b| {
        a.uri
            .as_str()
            .cmp(b.uri.as_str())
            .then_with(|| a.range.start.line.cmp(&b.range.start.line))
            .then_with(|| a.range.start.character.cmp(&b.range.start.character))
    });
    locs
}

/// Highlight all occurrences of the symbol under the cursor in the current document,
/// distinguishing Read vs Write access.
pub fn provide_document_highlights(doc: &DocumentState, pos: Position) -> Vec<DocumentHighlight> {
    let offset = doc.parsed.line_index.position_to_offset(&doc.text, pos);
    let Some((word, _, _)) = word_at_offset(&doc.text, offset) else {
        return Vec::new();
    };

    let local_scope = doc
        .parsed
        .find_local_at(&word, offset)
        .map(|l| (l.scope_start, l.scope_end))
        .or_else(|| {
            doc.parsed.enclosing_fn(offset).and_then(|f| {
                f.params
                    .iter()
                    .find(|p| p.name == word)
                    .map(|_| (f.start, f.end))
            })
        });

    doc.parsed
        .occurrences
        .iter()
        .filter(|occ| {
            if occ.name != word {
                return false;
            }
            if let Some((s, e)) = local_scope {
                !occ.is_member && occ.start >= s && occ.end <= e
            } else {
                true
            }
        })
        .map(|occ| DocumentHighlight {
            range: doc.parsed.range_for(&doc.text, occ.start, occ.end),
            kind: Some(if occ.is_write {
                DocumentHighlightKind::WRITE
            } else {
                DocumentHighlightKind::READ
            }),
        })
        .collect()
}

/// Local hierarchical `DocumentSymbol` outline fallback.
#[allow(deprecated)]
pub fn provide_local_document_symbols(doc: &DocumentState) -> Vec<DocumentSymbol> {
    doc.parsed
        .decls
        .iter()
        .map(|d| {
            let mut children = Vec::new();
            for f in &d.fields {
                let r = doc.parsed.range_for(&doc.text, f.start, f.end);
                children.push(DocumentSymbol {
                    name: f.name.clone(),
                    detail: Some(f.ty.clone()),
                    kind: SymbolKind::FIELD,
                    tags: None,
                    deprecated: None,
                    range: r,
                    selection_range: r,
                    children: None,
                });
            }
            for v in &d.variants {
                let r = doc.parsed.range_for(&doc.text, v.start, v.end);
                children.push(DocumentSymbol {
                    name: v.name.clone(),
                    detail: v.payload.clone(),
                    kind: SymbolKind::ENUM_MEMBER,
                    tags: None,
                    deprecated: None,
                    range: r,
                    selection_range: r,
                    children: None,
                });
            }

            let display_name = if d.kind == DeclKind::Method {
                match &d.receiver_type {
                    Some(ty) => format!("{ty}.{}", d.name),
                    None => d.name.clone(),
                }
            } else {
                d.name.clone()
            };

            DocumentSymbol {
                name: display_name,
                detail: Some(d.signature.clone()),
                kind: d.kind.to_lsp_symbol_kind(),
                tags: None,
                deprecated: None,
                range: doc.parsed.range_for(&doc.text, d.start, d.end),
                selection_range: doc.parsed.range_for(&doc.text, d.name_start, d.name_end),
                children: if children.is_empty() {
                    None
                } else {
                    Some(children)
                },
            }
        })
        .collect()
}

/// Local `workspace/symbol` search fallback.
#[allow(deprecated)]
pub fn provide_local_workspace_symbols(
    workspace: &Workspace,
    query: &str,
) -> Vec<SymbolInformation> {
    let q = query.to_lowercase();
    let mut out = Vec::new();
    for entry in workspace.docs.iter() {
        let uri = entry.key();
        let dstate = entry.value();
        for d in &dstate.parsed.decls {
            let full_name = match (&d.namespace, &d.receiver_type) {
                (Some(ns), Some(ty)) => format!("{ns}.{ty}.{}", d.name),
                (Some(ns), None) => format!("{ns}.{}", d.name),
                (None, Some(ty)) => format!("{ty}.{}", d.name),
                (None, None) => d.name.clone(),
            };
            if !q.is_empty() && !full_name.to_lowercase().contains(&q) {
                continue;
            }
            out.push(SymbolInformation {
                name: full_name,
                kind: d.kind.to_lsp_symbol_kind(),
                tags: None,
                deprecated: None,
                location: Location::new(
                    uri.clone(),
                    dstate
                        .parsed
                        .range_for(&dstate.text, d.name_start, d.name_end),
                ),
                container_name: d.namespace.clone(),
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn provide_local_folding_ranges(doc: &DocumentState) -> Vec<FoldingRange> {
    doc.parsed.folding_ranges.clone()
}
