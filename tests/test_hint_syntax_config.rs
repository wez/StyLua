#[cfg(feature = "luau")]
use stylua_lib::{format_code, Config, OutputVerification};

#[test]
#[cfg(feature = "luau")]
fn test_nested_luau_generics_parse_with_default_syntax() {
    let code = r#"
        export type Foo = A<B<C>>
    "#;
    let result = format_code(code, Config::default(), None, OutputVerification::Full);
    assert_eq!(result.unwrap(), "export type Foo = A<B<C>>\n");
}

#[test]
#[cfg(all(feature = "luau", feature = "lua52"))]
fn test_hint_syntax_lua52_for_labels() {
    let code = r#"
        do
            local x = 1
            ::continue::
        end
    "#;
    let result = format_code(code, Config::default(), None, OutputVerification::None);
    let error = result.unwrap_err().to_string();
    assert!(error.ends_with("hint: this looks like a conflict with Luau and Lua 5.2 label syntax, add `syntax = \"Lua52\"` to stylua.toml to resolve"));
}
