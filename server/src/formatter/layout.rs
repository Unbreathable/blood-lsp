use std::collections::{HashMap, HashSet};
use tree_sitter::{Node, Parser};

pub fn format(parser: &mut Parser, source: &str) -> String {
    let original = parser.parse(source, None).expect("Blood parse");
    if original.root_node().has_error() || source.trim().is_empty() {
        return source.to_owned();
    }

    let tokens = tokens(original.root_node());
    let layout = render(source, &tokens);
    let parsed = parser.parse(&layout, None).expect("formatted Blood parse");
    // Blood can interpret newlines and even adjacent punctuation differently.
    // Check both the syntax tree and every token's original bytes.
    if parsed.root_node().has_error()
        || parsed.root_node().to_sexp() != original.root_node().to_sexp()
        || !same_tokens(&tokens, source, parsed.root_node(), &layout)
    {
        return source.to_owned();
    }
    layout
}

fn tokens(root: Node<'_>) -> Vec<Node<'_>> {
    let mut result = Vec::new();
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        let literal = matches!(
            node.kind(),
            "string" | "raw_string" | "block_string" | "bytes_string" | "c_string"
        );
        if !literal && cursor.goto_first_child() {
            continue;
        }
        if !node.byte_range().is_empty() {
            result.push(node);
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return result;
            }
        }
    }
}

fn same_tokens(original: &[Node<'_>], source: &str, parsed: Node<'_>, output: &str) -> bool {
    let actual = tokens(parsed);
    original.len() == actual.len()
        && original.iter().zip(actual).all(|(before, after)| {
            before.kind() == after.kind()
                && source[before.byte_range()] == output[after.byte_range()]
        })
}

fn parent(node: Node<'_>) -> &str {
    node.parent().map_or("", |parent| parent.kind())
}

fn generic(node: Node<'_>) -> bool {
    matches!(node.kind(), "<" | ">") && matches!(parent(node), "type_parameters" | "type_arguments")
}

fn indent_change(node: Node<'_>) -> isize {
    match node.kind() {
        "{" | "[" | "(" => 1,
        "}" | "]" | ")" => -1,
        "<" if generic(node) => 1,
        ">" if generic(node) => -1,
        _ => 0,
    }
}

fn render(source: &str, tokens: &[Node<'_>]) -> String {
    let mut output = String::with_capacity(source.len());
    let tight_operators = tight_operators(tokens);
    let mut depth = 0;
    let mut stack = Vec::<(Node<'_>, usize)>::new();
    for (index, &right) in tokens.iter().enumerate() {
        let change = indent_change(right);
        if change < 0 {
            if let Some((_, indent)) = stack.pop() {
                depth -= indent;
            }
        }
        if index > 0 {
            let left = tokens[index - 1];
            let gap = &source[left.end_byte()..right.start_byte()];
            let mut breaks = gap.bytes().filter(|&byte| byte == b'\n').count();
            if breaks == 1 && ends_namespace(left) {
                breaks = 2;
            }
            if breaks == 0 && separates_record_fields(left, right) {
                breaks = 1;
            }
            if breaks > 0 {
                output.push_str(if breaks == 1 { "\n" } else { "\n\n" });
                let closed_indent: usize = tokens[index + 1..]
                    .iter()
                    .take_while(|node| {
                        change < 0
                            && node.start_position().row == right.start_position().row
                            && indent_change(**node) < 0
                    })
                    .zip(stack.iter().rev())
                    .map(|(_, (_, indent))| indent)
                    .sum();
                output.push_str(&"\t".repeat(depth - closed_indent));
            } else {
                output.push_str(horizontal_space(left, right, &tight_operators));
            }
        }
        output.push_str(&source[right.byte_range()]);
        if change > 0 {
            let same_continuation = right.kind() == "("
                && stack.last().is_some_and(|(outer, _)| {
                    outer.kind() == "(" && outer.start_position().row == right.start_position().row
                });
            let indent = usize::from(!same_continuation);
            stack.push((right, indent));
            depth += indent;
        }
    }
    output.push('\n');
    output
}

fn separates_record_fields(left: Node<'_>, right: Node<'_>) -> bool {
    if matches!(right.kind(), "line_comment" | "doc_comment")
        || (left.kind(), right.kind()) == ("{", "}")
    {
        return false;
    }
    let record = |node| matches!(parent(node), "struct_item" | "enum_item");
    if (left.kind() == "{" && record(left)) || (right.kind() == "}" && record(right)) {
        return true;
    }

    let mut node = right;
    while let Some(parent) = node
        .parent()
        .filter(|parent| parent.start_byte() == right.start_byte())
    {
        if matches!(parent.kind(), "field" | "variant") && record(parent) {
            return true;
        }
        node = parent;
    }
    false
}

fn ends_namespace(token: Node<'_>) -> bool {
    let mut node = token;
    while let Some(parent) = node.parent() {
        if parent.end_byte() != token.end_byte() {
            return false;
        }
        if parent.kind() == "namespace_item" {
            return true;
        }
        node = parent;
    }
    false
}

fn arithmetic_group(operator: &str) -> Option<usize> {
    match operator {
        "+" | "-" | "|" | "^" => Some(0),
        "*" | "/" | "%" | "<<" | ">>" | "&" => Some(1),
        _ => None,
    }
}

fn tight_operators(tokens: &[Node<'_>]) -> HashSet<usize> {
    let mut expressions = HashMap::<usize, (bool, Vec<usize>)>::new();
    let mut tight = HashSet::new();
    for &token in tokens {
        let Some(group) = arithmetic_group(token.kind()).filter(|_| parent(token) == "binary_expr")
        else {
            continue;
        };
        let mut root = token.parent().expect("binary operator parent");
        while parent(root) == "binary_expr" {
            root = root.parent().expect("binary expression parent");
        }

        // gofmt uses tight arithmetic in calls with multiple arguments.
        if let Some(argument) = root.parent().filter(|parent| parent.kind() == "argument") {
            if [argument.prev_named_sibling(), argument.next_named_sibling()]
                .into_iter()
                .flatten()
                .any(|sibling| sibling.kind() == "argument")
            {
                tight.insert(token.start_byte());
                continue;
            }
        }

        // Within mixed arithmetic, multiplicative operators bind visually.
        let (additive, multiplicative) = expressions.entry(root.id()).or_default();
        if group == 0 {
            *additive = true;
        } else {
            multiplicative.push(token.start_byte());
        }
    }
    for (additive, multiplicative) in expressions.into_values() {
        if additive {
            tight.extend(multiplicative);
        }
    }
    tight
}

fn closure_pipe(node: Node<'_>) -> bool {
    node.kind() == "|" && matches!(parent(node), "closure" | "pipe_closure_type")
}

fn opening_pipe(node: Node<'_>) -> bool {
    node.parent()
        .is_some_and(|parent| parent.start_byte() == node.start_byte())
}

fn horizontal_space(left: Node<'_>, right: Node<'_>, tight: &HashSet<usize>) -> &'static str {
    let (a, b) = (left.kind(), right.kind());
    let space = match (a, b) {
        (_, "line_comment" | "doc_comment") => true,
        (_, _) if tight.contains(&left.start_byte()) || tight.contains(&right.start_byte()) => {
            matches!((a, b), ("-", "-") | ("+", "+") | ("&", "&"))
        }
        ("{", "}") | (_, "," | ";" | ":" | ")" | "]" | "?" | "::") => false,
        ("(" | "[" | "@" | "$" | "::", _) => false,
        (_, ".") if parent(right) != "implicit_variant" && parent(right) != "construct_expr" => {
            false
        }
        (".", _) => false,
        (_, "<" | ">") if generic(right) => false,
        ("<", _) if generic(left) => false,
        (_, "(")
            if matches!(
                parent(right),
                "parameters"
                    | "call_expr"
                    | "generic_call_expr"
                    | "attribute"
                    | "variant"
                    | "fn_type"
                    | "continue_expr"
                    | "loop_expr"
                    | "with_timeout_expr"
            ) =>
        {
            false
        }
        (_, "[") if parent(right) == "index_expr" => false,
        (_, "{" | "}") => parent(right) != "construct_expr",
        ("{", _) => parent(left) != "construct_expr",
        (".." | "..=", _) => false,
        (_, ".." | "..=") if parent(right) != "spread" => false,
        ("-" | "!" | "~", _) if parent(left) == "unary_expr" => (a, b) == ("-", "-"),
        _ if closure_pipe(left) => !opening_pipe(left),
        _ if closure_pipe(right) => opening_pipe(right),
        _ => true,
    };
    if space {
        " "
    } else {
        ""
    }
}
