use std::path::{Path, PathBuf};
use std::sync::Arc;

use dashmap::DashMap;
use tower_lsp::lsp_types::Url;
use walkdir::WalkDir;

use crate::parser::{parse_document, Decl, DeclKind, ParsedDoc};

#[derive(Debug, Clone)]
pub struct DocumentState {
    pub uri: Url,
    pub text: String,
    pub version: Option<i32>,
    pub is_open: bool,
    pub parsed: Arc<ParsedDoc>,
}

/// Multi-file Blood workspace index with live open-document overlays.
#[derive(Debug, Default)]
pub struct Workspace {
    pub docs: DashMap<Url, DocumentState>,
    root_path: std::sync::RwLock<Option<PathBuf>>,
}

impl Workspace {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_root(&self, root: PathBuf) {
        if let Ok(mut guard) = self.root_path.write() {
            *guard = Some(root);
        }
    }

    pub fn root(&self) -> Option<PathBuf> {
        self.root_path.read().ok().and_then(|g| g.clone())
    }

    /// Scan all `.blood` files under `root` (excluding `.blood/`, `.git/`, `target/`, `node_modules/`).
    pub fn index_root(&self, root: &Path) {
        self.set_root(root.to_path_buf());
        let walker = WalkDir::new(root)
            .follow_links(false)
            .max_depth(12)
            .into_iter()
            .filter_entry(|e| {
                let name = e.file_name().to_string_lossy();
                if e.depth() > 0 && e.file_type().is_dir() {
                    return !matches!(
                        name.as_ref(),
                        ".blood" | ".git" | "target" | "node_modules" | "dist" | "out"
                    );
                }
                true
            });

        for entry in walker.flatten() {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("blood") {
                continue;
            }
            let Ok(uri) = Url::from_file_path(path) else {
                continue;
            };
            // Don't overwrite already-open editor buffers
            if self.docs.get(&uri).is_some_and(|d| d.is_open) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(path) {
                let parsed = Arc::new(parse_document(&text));
                self.docs.insert(
                    uri.clone(),
                    DocumentState {
                        uri,
                        text,
                        version: None,
                        is_open: false,
                        parsed,
                    },
                );
            }
        }
    }

    pub fn open_doc(&self, uri: Url, text: String, version: i32) {
        let parsed = Arc::new(parse_document(&text));
        self.docs.insert(
            uri.clone(),
            DocumentState {
                uri,
                text,
                version: Some(version),
                is_open: true,
                parsed,
            },
        );
    }

    pub fn update_doc(&self, uri: &Url, text: String, version: i32) {
        let parsed = Arc::new(parse_document(&text));
        self.docs.insert(
            uri.clone(),
            DocumentState {
                uri: uri.clone(),
                text,
                version: Some(version),
                is_open: true,
                parsed,
            },
        );
    }

    pub fn close_doc(&self, uri: &Url) {
        if let Ok(path) = uri.to_file_path() {
            if let Ok(disk_text) = std::fs::read_to_string(&path) {
                let parsed = Arc::new(parse_document(&disk_text));
                self.docs.insert(
                    uri.clone(),
                    DocumentState {
                        uri: uri.clone(),
                        text: disk_text,
                        version: None,
                        is_open: false,
                        parsed,
                    },
                );
                return;
            }
        }
        self.docs.remove(uri);
    }

    pub fn get(&self, uri: &Url) -> Option<DocumentState> {
        self.docs.get(uri).map(|r| r.clone())
    }

    /// Find all declarations matching `name` across the workspace (prioritizing `current_uri`).
    pub fn find_decls_by_name(&self, name: &str, current_uri: Option<&Url>) -> Vec<(Url, Decl)> {
        let mut results = Vec::new();
        for entry in self.docs.iter() {
            let uri = entry.key();
            for d in &entry.value().parsed.decls {
                if d.name == name {
                    results.push((uri.clone(), d.clone()));
                }
            }
        }
        if let Some(cur) = current_uri {
            results.sort_by_key(|(u, _)| if u == cur { 0 } else { 1 });
        }
        results
    }

    /// Find a struct or enum declaration by type name across the workspace.
    pub fn find_type_decl(&self, type_name: &str) -> Option<(Url, Decl)> {
        let clean = strip_generic_and_view(type_name);
        let short = clean.rsplit('.').next().unwrap_or(clean);
        for entry in self.docs.iter() {
            for d in &entry.value().parsed.decls {
                if matches!(d.kind, DeclKind::Struct | DeclKind::Enum | DeclKind::Trait)
                    && d.name == short
                {
                    return Some((entry.key().clone(), d.clone()));
                }
            }
        }
        None
    }

    /// Find all methods declared for `type_name` (via `fn Type.method(...)` or `impl Type { ... }`).
    pub fn find_methods_for_type(&self, type_name: &str) -> Vec<(Url, Decl)> {
        let clean = strip_generic_and_view(type_name);
        let short = clean.rsplit('.').next().unwrap_or(clean);
        let mut out = Vec::new();
        for entry in self.docs.iter() {
            for d in &entry.value().parsed.decls {
                if d.kind == DeclKind::Method && d.receiver_type.as_deref() == Some(short) {
                    out.push((entry.key().clone(), d.clone()));
                }
            }
        }
        out
    }

    /// Infer the type of an expression or identifier `expr` at `offset` within `doc`.
    pub fn infer_expr_type(
        &self,
        doc: &DocumentState,
        expr: &str,
        offset: usize,
    ) -> Option<String> {
        let trimmed = expr.trim();
        if trimmed.is_empty() {
            return None;
        }
        // Check local variable bindings first
        if let Some(local) = doc.parsed.find_local_at(trimmed, offset) {
            if let Some(ty) = &local.inferred_type {
                return Some(ty.clone());
            }
            // Try inferring from RHS function call return type
            if let Some(call_name) = extract_callee_name(&local.rhs_expr) {
                if let Some((_, decl)) = self.find_decls_by_name(&call_name, Some(&doc.uri)).first()
                {
                    if let Some(ret) = &decl.return_type {
                        return Some(ret.clone());
                    }
                }
            }
        }
        // Check enclosing function parameters
        if let Some(enclosing) = doc.parsed.enclosing_fn(offset) {
            if let Some(param) = enclosing.params.iter().find(|p| p.name == trimmed) {
                if !param.ty.is_empty() {
                    return Some(param.ty.clone());
                }
            }
        }
        // Check literal or constructor
        if let Some(ty) = crate::parser::infer_literal_type(trimmed) {
            return Some(ty);
        }
        // Check direct function call `foo(...)`
        if let Some(call_name) = extract_callee_name(trimmed) {
            if let Some((_, decl)) = self.find_decls_by_name(&call_name, Some(&doc.uri)).first() {
                if let Some(ret) = &decl.return_type {
                    return Some(ret.clone());
                }
            }
        }
        // Check chained field access `a.b`
        if let Some((base, field)) = trimmed.rsplit_once('.') {
            if let Some(base_ty) = self.infer_expr_type(doc, base, offset) {
                if let Some((_, struct_decl)) = self.find_type_decl(&base_ty) {
                    if let Some(f) = struct_decl.fields.iter().find(|f| f.name == field) {
                        return Some(f.ty.clone());
                    }
                }
            }
        }
        // Check if `trimmed` is itself a type name
        if self.find_type_decl(trimmed).is_some() {
            return Some(trimmed.to_string());
        }
        None
    }
}

pub fn strip_generic_and_view(ty: &str) -> &str {
    let t = ty.trim();
    let t = t.strip_prefix("view ").unwrap_or(t).trim();
    t.split('<').next().unwrap_or(t).trim()
}

pub fn extract_callee_name(expr: &str) -> Option<String> {
    let paren = expr.find('(')?;
    let head = expr[..paren].trim();
    let head = head.split('<').next().unwrap_or(head).trim();
    let name = head.rsplit('.').next().unwrap_or(head).trim();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    Some(name.to_string())
}
