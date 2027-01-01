use crate::{
    context::{create_indent_trivia, create_newline_trivia, Context},
    formatters::{
        general::format_token_reference,
        trivia::{FormatTriviaType, UpdateTrailingTrivia},
        trivia_util::trivia_is_singleline_comment,
    },
    shape::Shape,
};
use full_moon::{
    ast::{lua54::Attribute, span::ContainedSpan},
    tokenizer::{Token, TokenType},
};

/// Formats an attribute that precedes a name list, as in `local <const> a, b`.
/// The separating space goes after the closing bracket and before the name
/// list.
pub fn format_prefix_attribute(ctx: &Context, attribute: &Attribute, shape: Shape) -> Attribute {
    // A trailing line comment must end with a newline, or it would swallow the
    // name list that follows it.
    let end_line = || vec![create_newline_trivia(ctx), create_indent_trivia(ctx, shape)];

    let (open, close) = attribute.brackets().tokens();
    let mut open = format_token_reference(ctx, open, shape);
    let mut close = format_token_reference(ctx, close, shape);
    if open.trailing_trivia().any(trivia_is_singleline_comment) {
        open = open.update_trailing_trivia(FormatTriviaType::Append(end_line()));
    }
    let name = format_token_reference(ctx, attribute.name(), shape);
    let name = if name.trailing_trivia().any(trivia_is_singleline_comment) {
        name.update_trailing_trivia(FormatTriviaType::Append(end_line()))
    } else {
        name
    };
    let separator = if close.trailing_trivia().any(trivia_is_singleline_comment) {
        end_line()
    } else {
        vec![Token::new(TokenType::spaces(1))]
    };
    close = close.update_trailing_trivia(FormatTriviaType::Append(separator));
    let brackets = ContainedSpan::new(open, close);

    Attribute::new(name).with_brackets(brackets)
}
