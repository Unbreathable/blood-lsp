use tower_lsp::lsp_types::{
    Documentation, MarkupContent, MarkupKind, ParameterInformation, ParameterLabel, Position,
    SignatureHelp, SignatureInformation,
};

use crate::parser::DeclKind;
use crate::stdlib::lookup_std_entry;
use crate::text::clamp_char_boundary;
use crate::workspace::{DocumentState, Workspace};

pub fn provide_signature_help(
    workspace: &Workspace,
    doc: &DocumentState,
    pos: Position,
) -> Option<SignatureHelp> {
    let offset = doc.parsed.line_index.position_to_offset(&doc.text, pos);
    let prefix = &doc.text[..clamp_char_boundary(&doc.text, offset)];

    let (callee_expr, active_param) = find_active_call(prefix)?;

    // 1. Check qualified stdlib signature (`std.sys.Fs.read_text`, `std.text.join`, ...)
    if let Some(entry) = lookup_std_entry(&callee_expr) {
        let params = extract_sig_params(entry.detail);
        let sig = SignatureInformation {
            label: format!("{} : {}", entry.path, entry.detail),
            documentation: Some(Documentation::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value: entry.doc.to_string(),
            })),
            parameters: Some(params),
            active_parameter: Some(active_param),
        };
        return Some(SignatureHelp {
            signatures: vec![sig],
            active_signature: Some(0),
            active_parameter: Some(active_param),
        });
    }

    // 2. Check workspace declarations (functions & methods)
    let short_name = callee_expr.rsplit('.').next().unwrap_or(&callee_expr);
    let is_method_call = callee_expr.contains('.');
    let decls = workspace.find_decls_by_name(short_name, Some(&doc.uri));

    let mut signatures = Vec::new();
    for (_, d) in decls {
        if !matches!(d.kind, DeclKind::Function | DeclKind::Method) {
            continue;
        }
        let skip =
            usize::from(is_method_call && d.kind == DeclKind::Method && !d.params.is_empty());
        let params: Vec<ParameterInformation> = d
            .params
            .iter()
            .skip(skip)
            .map(|p| {
                let label = match &p.modifier {
                    Some(m) => format!("{m} {}: {}", p.name, p.ty),
                    None => format!("{}: {}", p.name, p.ty),
                };
                ParameterInformation {
                    label: ParameterLabel::Simple(label),
                    documentation: None,
                }
            })
            .collect();

        signatures.push(SignatureInformation {
            label: d.signature.clone(),
            documentation: d.doc.as_ref().map(|doc_str| {
                Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: doc_str.clone(),
                })
            }),
            parameters: Some(params),
            active_parameter: Some(active_param),
        });
    }

    if signatures.is_empty() {
        return None;
    }

    Some(SignatureHelp {
        signatures,
        active_signature: Some(0),
        active_parameter: Some(active_param),
    })
}

/// Walk backwards from cursor to find the innermost unclosed `(` and count commas at depth 0.
fn find_active_call(prefix: &str) -> Option<(String, u32)> {
    let bytes = prefix.as_bytes();
    let mut depth_paren = 0i32;
    let mut depth_bracket = 0i32;
    let mut depth_brace = 0i32;
    let mut in_string = false;
    let mut commas = 0u32;
    let mut open_paren = None;

    let mut i = bytes.len();
    while i > 0 {
        i -= 1;
        let b = bytes[i];
        if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_string = !in_string;
            continue;
        }
        if in_string {
            continue;
        }
        match b {
            b')' => depth_paren += 1,
            b'(' => {
                if depth_paren == 0 && depth_bracket == 0 && depth_brace == 0 {
                    open_paren = Some(i);
                    break;
                }
                depth_paren -= 1;
            }
            b']' => depth_bracket += 1,
            b'[' => depth_bracket = (depth_bracket - 1).max(0),
            b'}' => depth_brace += 1,
            b'{' => depth_brace = (depth_brace - 1).max(0),
            b',' if depth_paren == 0 && depth_bracket == 0 && depth_brace == 0 => {
                commas += 1;
            }
            _ => {}
        }
    }

    let open = open_paren?;
    let mut end = open;
    while end > 0 && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    // Skip optional generic `<T>` right before `(`
    if end > 0 && bytes[end - 1] == b'>' {
        let mut g = 0i32;
        while end > 0 {
            end -= 1;
            if bytes[end] == b'>' {
                g += 1;
            } else if bytes[end] == b'<' {
                g -= 1;
                if g == 0 {
                    break;
                }
            }
        }
    }

    let mut start = end;
    while start > 0 {
        let c = bytes[start - 1] as char;
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '#') {
            start -= 1;
        } else {
            break;
        }
    }
    if start == end {
        return None;
    }

    Some((prefix[start..end].to_string(), commas))
}

fn extract_sig_params(sig: &str) -> Vec<ParameterInformation> {
    let Some(open) = sig.find('(') else {
        return Vec::new();
    };
    let Some(close) = sig[open..].find(')').map(|o| open + o) else {
        return Vec::new();
    };
    let inner = sig[open + 1..close].trim();
    if inner.is_empty() {
        return Vec::new();
    }
    inner
        .split(',')
        .map(|p| ParameterInformation {
            label: ParameterLabel::Simple(p.trim().to_string()),
            documentation: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nested_call_and_param_index() {
        let s = "std.text.join(parts, ";
        assert_eq!(find_active_call(s), Some(("std.text.join".to_string(), 1)));

        let s2 = "area(foo(1, 2), ";
        assert_eq!(find_active_call(s2), Some(("area".to_string(), 1)));
    }
}
