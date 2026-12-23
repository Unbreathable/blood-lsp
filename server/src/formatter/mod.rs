mod layout;

use tower_lsp::lsp_types::TextEdit;

use crate::text::LineIndex;
use tree_sitter::Parser;
use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_blood() -> *const ();
}

fn blood_parser() -> Parser {
    let mut parser = Parser::new();
    let language = unsafe { LanguageFn::from_raw(tree_sitter_blood) };
    parser
        .set_language(&language.into())
        .expect("Blood grammar ABI");
    parser
}

pub fn document_edits(source: &str) -> Vec<TextEdit> {
    let formatted = layout::format(&mut blood_parser(), source);
    if formatted == source {
        return Vec::new();
    }

    vec![TextEdit {
        range: LineIndex::new(source).span_to_range(source, 0, source.len()),
        new_text: formatted,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indents_blocks_lists_and_comments() {
        let mut parser = blood_parser();
        let input = "namespace example\nfn demo() {\n// Note\nlet values = [\n1,\n2,\n]\n}\n";
        let expected =
            "namespace example\n\nfn demo() {\n\t// Note\n\tlet values = [\n\t\t1,\n\t\t2,\n\t]\n}\n";
        assert_eq!(layout::format(&mut parser, input), expected);
        assert_eq!(layout::format(&mut parser, expected), expected);
    }

    #[test]
    fn preserves_multiline_string_and_invalid_input() {
        let mut parser = blood_parser();
        let input = "namespace example\nfn message() -> str {\n\"\"\"\n  text {\n x\n\"\"\"\n}\n";
        let expected =
            input
                .replace("example\n", "example\n\n")
                .replacen("\n\"\"\"", "\n\t\"\"\"", 1);
        assert_eq!(layout::format(&mut parser, input), expected);
        let invalid = "fn unfinished(\n";
        assert_eq!(layout::format(&mut parser, invalid), invalid);
    }

    #[test]
    fn formats_arithmetic_and_nested_closers() {
        let mut parser = blood_parser();
        let input = "namespace example\nfn calc(a:i64,b:i64)->i64{a+2*b}\nfn nested(){\nf(g(\n 1,\n ))\n}\n";
        let expected = "namespace example\n\nfn calc(a: i64, b: i64) -> i64 { a + 2*b }\nfn nested() {\n\tf(g(\n\t\t1,\n\t))\n}\n";
        assert_eq!(layout::format(&mut parser, input), expected);
        assert_eq!(layout::format(&mut parser, expected), expected);
    }
    #[test]
    fn expands_nonempty_records_and_preserves_empty_ones() {
        let mut parser = blood_parser();
        let input = "namespace example\nstruct Pair{a:i64 b:i64}\nstruct Empty{}\n";
        let expected =
            "namespace example\n\nstruct Pair {\n\ta: i64\n\tb: i64\n}\nstruct Empty {}\n";
        assert_eq!(layout::format(&mut parser, input), expected);
    }
}
