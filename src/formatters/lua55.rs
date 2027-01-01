use crate::{
    context::{create_indent_trivia, create_newline_trivia, Context},
    fmt_symbol,
    formatters::{
        assignment::format_declaration_no_trivia,
        general::format_token_reference,
        trivia::{FormatTriviaType, UpdateTrailingTrivia, UpdateTrivia},
        trivia_util::trivia_is_singleline_comment,
    },
    shape::Shape,
};
use full_moon::{
    ast::{
        lua54::Attribute,
        lua55::{Global, GlobalAssignment, GlobalWildcard},
        span::ContainedSpan,
        LocalAssignment,
    },
    tokenizer::{Token, TokenReference, TokenType},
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

/// Returns the `global` keyword token that starts `global`.
pub fn global_token(global: &Global) -> &TokenReference {
    match global {
        Global::Assignment(assignment) => assignment.global_token(),
        Global::Wildcard(wildcard) => wildcard.global_token(),
        other => panic!("unknown node {:?}", other),
    }
}

/// Returns `global` with its `global` keyword token replaced by `token`.
pub fn with_global_token(global: Global, token: TokenReference) -> Global {
    match global {
        Global::Assignment(assignment) => Global::Assignment(assignment.with_global_token(token)),
        Global::Wildcard(wildcard) => Global::Wildcard(wildcard.with_global_token(token)),
        other => panic!("unknown node {:?}", other),
    }
}

// A `global` name list has the same grammar as a `local` name list apart from
// its keyword. These conversions reuse the formatting and trivia handling
// written for `LocalAssignment`.

/// Returns `assignment` as a `LocalAssignment` whose `local` token is the
/// `global` token.
pub fn global_as_local_assignment(assignment: &GlobalAssignment) -> LocalAssignment {
    let local_assignment = LocalAssignment::new(assignment.names().to_owned())
        .with_local_token(assignment.global_token().to_owned())
        .with_prefix_attribute(assignment.prefix_attribute().cloned())
        .with_attributes(assignment.attributes().map(|x| x.cloned()).collect())
        .with_equal_token(assignment.equal_token().cloned())
        .with_expressions(assignment.expressions().to_owned());
    #[cfg(feature = "luau")]
    let local_assignment = local_assignment
        .with_type_specifiers(assignment.type_specifiers().map(|x| x.cloned()).collect());
    local_assignment
}

/// Returns the `GlobalAssignment` equivalent of `local_assignment`.
pub fn local_assignment_as_global(local_assignment: LocalAssignment) -> GlobalAssignment {
    let assignment = GlobalAssignment::new(local_assignment.names().to_owned())
        .with_global_token(local_assignment.local_token().to_owned())
        .with_prefix_attribute(local_assignment.prefix_attribute().cloned())
        .with_attributes(local_assignment.attributes().map(|x| x.cloned()).collect())
        .with_equal_token(local_assignment.equal_token().cloned())
        .with_expressions(local_assignment.expressions().to_owned());
    #[cfg(feature = "luau")]
    let assignment = assignment.with_type_specifiers(
        local_assignment
            .type_specifiers()
            .map(|x| x.cloned())
            .collect(),
    );
    assignment
}

fn format_global_wildcard(
    ctx: &Context,
    wildcard: &GlobalWildcard,
    shape: Shape,
) -> GlobalWildcard {
    const GLOBAL_KEYWORD: &str = "global ";
    let global_token = fmt_symbol!(ctx, wildcard.global_token(), GLOBAL_KEYWORD, shape);
    let shape = shape + GLOBAL_KEYWORD.len();
    let prefix_attribute = wildcard
        .prefix_attribute()
        .map(|attribute| format_prefix_attribute(ctx, attribute, shape));
    let shape = shape + prefix_attribute.as_ref().map_or(0, |x| x.to_string().len());
    let star_token = fmt_symbol!(ctx, wildcard.star_token(), "*", shape);

    GlobalWildcard::new(star_token)
        .with_global_token(global_token)
        .with_prefix_attribute(prefix_attribute)
}

/// Formats a `global` statement without adding indentation or a trailing newline.
pub fn format_global_no_trivia(ctx: &Context, global: &Global, shape: Shape) -> Global {
    match global {
        Global::Assignment(assignment) => {
            Global::Assignment(local_assignment_as_global(format_declaration_no_trivia(
                ctx,
                &global_as_local_assignment(assignment),
                "global ",
                shape,
            )))
        }
        Global::Wildcard(wildcard) => {
            Global::Wildcard(format_global_wildcard(ctx, wildcard, shape))
        }
        other => panic!("unknown node {:?}", other),
    }
}

/// Formats a `global` statement on its own indented line.
pub fn format_global(ctx: &Context, global: &Global, shape: Shape) -> Global {
    format_global_no_trivia(ctx, global, shape).update_trivia(
        FormatTriviaType::Append(vec![create_indent_trivia(ctx, shape)]),
        FormatTriviaType::Append(vec![create_newline_trivia(ctx)]),
    )
}
