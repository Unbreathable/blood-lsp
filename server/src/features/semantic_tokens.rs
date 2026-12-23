use std::collections::HashSet;

use tower_lsp::lsp_types::{
    SemanticToken, SemanticTokenModifier, SemanticTokenType, SemanticTokens, SemanticTokensLegend,
};

use crate::parser::{DeclKind, TokenKind};
use crate::workspace::{DocumentState, Workspace};

pub const TOKEN_TYPES: &[SemanticTokenType] = &[
    SemanticTokenType::NAMESPACE,   // 0
    SemanticTokenType::TYPE,        // 1
    SemanticTokenType::STRUCT,      // 2
    SemanticTokenType::ENUM,        // 3
    SemanticTokenType::ENUM_MEMBER, // 4
    SemanticTokenType::INTERFACE,   // 5 (trait / service)
    SemanticTokenType::FUNCTION,    // 6
    SemanticTokenType::METHOD,      // 7
    SemanticTokenType::PROPERTY,    // 8
    SemanticTokenType::PARAMETER,   // 9
    SemanticTokenType::VARIABLE,    // 10
    SemanticTokenType::KEYWORD,     // 11
    SemanticTokenType::DECORATOR,   // 12 (@attribute)
    SemanticTokenType::STRING,      // 13
    SemanticTokenType::NUMBER,      // 14
    SemanticTokenType::COMMENT,     // 15
    SemanticTokenType::OPERATOR,    // 16
];

pub const TOKEN_MODIFIERS: &[SemanticTokenModifier] = &[
    SemanticTokenModifier::DECLARATION,     // bit 0
    SemanticTokenModifier::DOCUMENTATION,   // bit 1
    SemanticTokenModifier::DEFAULT_LIBRARY, // bit 2
];

pub fn legend() -> SemanticTokensLegend {
    SemanticTokensLegend {
        token_types: TOKEN_TYPES.to_vec(),
        token_modifiers: TOKEN_MODIFIERS.to_vec(),
    }
}

pub fn provide_semantic_tokens(workspace: &Workspace, doc: &DocumentState) -> SemanticTokens {
    // Collect known type, enum, trait, function, and parameter names for semantic disambiguation
    let mut struct_names = HashSet::new();
    let mut enum_names = HashSet::new();
    let mut interface_names = HashSet::new();
    let mut fn_names = HashSet::new();
    let mut param_names = HashSet::new();
    let mut decl_starts = HashSet::new();

    for d in &doc.parsed.decls {
        decl_starts.insert(d.name_start);
        for p in &d.params {
            param_names.insert(p.name.as_str());
        }
    }

    for entry in workspace.docs.iter() {
        for d in &entry.value().parsed.decls {
            match d.kind {
                DeclKind::Struct => {
                    struct_names.insert(d.name.clone());
                }
                DeclKind::Enum => {
                    enum_names.insert(d.name.clone());
                }
                DeclKind::Trait | DeclKind::Service => {
                    interface_names.insert(d.name.clone());
                }
                DeclKind::Function | DeclKind::Method => {
                    fn_names.insert(d.name.clone());
                }
                _ => {}
            }
        }
    }

    let mut data = Vec::new();
    let mut prev_line = 0u32;
    let mut prev_start = 0u32;

    let tokens = &doc.parsed.tokens;
    for (i, tok) in tokens.iter().enumerate() {
        // Multi-line tokens (e.g. block strings) are split or emitted on their starting line
        let start_pos = doc
            .parsed
            .line_index
            .offset_to_position(&doc.text, tok.start);
        let end_pos = doc.parsed.line_index.offset_to_position(&doc.text, tok.end);
        if end_pos.line != start_pos.line {
            continue;
        }
        let length = end_pos.character.saturating_sub(start_pos.character);
        if length == 0 {
            continue;
        }

        let prev_text = i.checked_sub(1).map(|p| tokens[p].text.as_str());
        let next_text = tokens.get(i + 1).map(|t| t.text.as_str());

        let (token_type, mut modifiers) = match tok.kind {
            TokenKind::DocComment => (15u32, 1u32 << 1),
            TokenKind::Comment => (15, 0),
            TokenKind::String => (13, 0),
            TokenKind::Number => (14, 0),
            TokenKind::Bool => (11, 0),
            TokenKind::Keyword => (11, 0),
            TokenKind::TypeBuiltin => (1, 1 << 2),
            TokenKind::Attribute => (12, 0),
            TokenKind::Operator => (16, 0),
            TokenKind::Punct => continue,
            TokenKind::Ident | TokenKind::RawIdent => {
                if tok.text == "std" {
                    (0, 1 << 2)
                } else if matches!(
                    tok.text.as_str(),
                    "Vec" | "Map" | "Set" | "Option" | "Result" | "Box" | "OrderedMap" | "Bytes"
                ) {
                    (1, 1 << 2)
                } else if prev_text == Some("namespace") {
                    (0, 1)
                } else if struct_names.contains(&tok.text) {
                    (2, 0)
                } else if enum_names.contains(&tok.text) {
                    (3, 0)
                } else if interface_names.contains(&tok.text) {
                    (5, 0)
                } else if prev_text == Some(".") {
                    if next_text == Some("(") {
                        (7, 0) // method call
                    } else if tok
                        .text
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_uppercase())
                    {
                        (4, 0) // enum variant or nested type
                    } else {
                        (8, 0) // property / field
                    }
                } else if next_text == Some("(") || fn_names.contains(&tok.text) {
                    (6, 0) // function
                } else if param_names.contains(tok.text.as_str()) {
                    (9, 0)
                } else if tok
                    .text
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_uppercase())
                {
                    (1, 0)
                } else {
                    (10, 0)
                }
            }
        };

        if decl_starts.contains(&tok.start) {
            modifiers |= 1; // DECLARATION
        }

        let delta_line = start_pos.line - prev_line;
        let delta_start = if delta_line == 0 {
            start_pos.character - prev_start
        } else {
            start_pos.character
        };

        data.push(SemanticToken {
            delta_line,
            delta_start,
            length,
            token_type,
            token_modifiers_bitset: modifiers,
        });

        prev_line = start_pos.line;
        prev_start = start_pos.character;
    }

    SemanticTokens {
        result_id: None,
        data,
    }
}
