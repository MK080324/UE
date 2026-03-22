use serde::Serialize;
use tree_sitter::{Node, Parser};

/// A single syntax token for the frontend.
#[derive(Debug, Clone, Serialize)]
pub struct SyntaxToken {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub token_type: String,
}

/// Parse viewport text and extract syntax tokens.
///
/// `line_offset` is added to all line numbers so that tokens reference
/// absolute document lines (not viewport-relative lines).
///
/// Returns an empty Vec for unsupported languages.
pub fn parse_viewport(text: &str, language_name: &str, line_offset: usize) -> Vec<SyntaxToken> {
    let ts_language = match language_name {
        "json" => tree_sitter_json::LANGUAGE.into(),
        "yaml" => tree_sitter_yaml::LANGUAGE.into(),
        "markdown" => tree_sitter_md::LANGUAGE.into(),
        _ => return Vec::new(),
    };

    let mut parser = Parser::new();
    if parser.set_language(&ts_language).is_err() {
        tracing::warn!("Failed to set tree-sitter language for {language_name}");
        return Vec::new();
    }

    let tree = match parser.parse(text, None) {
        Some(t) => t,
        None => {
            tracing::warn!("Tree-sitter parse returned None for {language_name}");
            return Vec::new();
        }
    };

    let mut tokens = Vec::new();
    collect_tokens(tree.root_node(), language_name, line_offset, &mut tokens);
    tokens
}

/// Recursively walk the tree and collect tokens.
///
/// "Atomic" node types (e.g. strings, numbers, keywords) are emitted as a
/// single token covering the whole node.  Other internal nodes are recursed
/// into, and anonymous leaf nodes (punctuation) are emitted individually.
fn collect_tokens(
    node: Node<'_>,
    language: &str,
    line_offset: usize,
    tokens: &mut Vec<SyntaxToken>,
) {
    let kind = node.kind();

    // Check if this is an "atomic" node we should emit whole.
    if let Some(mut token_type) = map_atomic_type(kind, language) {
        // JSON special case: distinguish keys from value strings.
        if language == "json" && kind == "string" {
            if let Some(parent) = node.parent() {
                if parent.kind() == "pair" {
                    if let Some(first_child) = parent.child(0) {
                        if first_child.id() == node.id() {
                            token_type = "property";
                        }
                    }
                }
            }
        }

        push_token(node, line_offset, token_type, tokens);
        return;
    }

    if node.child_count() == 0 {
        // Anonymous leaf (punctuation, operators, etc.)
        if let Some(token_type) = map_leaf_type(kind) {
            push_token(node, line_offset, token_type, tokens);
        }
    } else {
        // Recurse into children.
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            collect_tokens(child, language, line_offset, tokens);
        }
    }
}

fn push_token(node: Node<'_>, line_offset: usize, token_type: &str, tokens: &mut Vec<SyntaxToken>) {
    let start = node.start_position();
    let end = node.end_position();
    tokens.push(SyntaxToken {
        start_line: start.row + line_offset,
        start_col: start.column,
        end_line: end.row + line_offset,
        end_col: end.column,
        token_type: token_type.to_string(),
    });
}

/// Map named node kinds that should be treated as atomic (whole-node) tokens.
fn map_atomic_type(kind: &str, language: &str) -> Option<&'static str> {
    match language {
        "json" => match kind {
            "string" => Some("string"),
            "number" => Some("number"),
            "null" | "true" | "false" => Some("keyword"),
            "escape_sequence" => Some("string.escape"),
            _ => None,
        },
        "yaml" => match kind {
            "string_scalar"
            | "single_quote_scalar"
            | "double_quote_scalar"
            | "block_scalar"
            | "flow_node" => Some("string"),
            "integer_scalar" | "float_scalar" => Some("number"),
            "boolean_scalar" | "null_scalar" => Some("keyword"),
            "comment" => Some("comment"),
            "tag" => Some("tag"),
            "anchor" | "alias" => Some("variable"),
            _ => None,
        },
        "markdown" => match kind {
            "atx_heading" | "setext_heading" => Some("heading"),
            "emphasis" => Some("emphasis"),
            "strong_emphasis" => Some("strong"),
            "code_span" | "fenced_code_block" | "code_fence_content" | "indented_code_block" => {
                Some("string")
            }
            "link_destination" | "link_text" => Some("link"),
            "html_block" | "html_tag" => Some("tag"),
            _ => None,
        },
        _ => None,
    }
}

/// Map anonymous leaf node kinds to token types (punctuation, operators).
fn map_leaf_type(kind: &str) -> Option<&'static str> {
    match kind {
        "{" | "}" | "[" | "]" | "(" | ")" => Some("punctuation.bracket"),
        ":" | "," | ";" => Some("punctuation.delimiter"),
        "-" | ">" | "<" | "=" | "!" | "|" | "&" => Some("operator"),
        _ => None,
    }
}
