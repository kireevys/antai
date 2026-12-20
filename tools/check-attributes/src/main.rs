//! Check Rust attributes in every source file passed by the pre-commit hook.
use std::{env, error::Error, fs, process::ExitCode};

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};

fn forbidden_attribute(tokens: TokenStream) -> Option<usize> {
    let mut tokens = tokens.into_iter();
    let TokenTree::Ident(name) = tokens.next()? else {
        return None;
    };
    match name.to_string().trim_start_matches("r#") {
        "expect" => Some(name.span().start().line),
        "cfg_attr" => {
            let TokenTree::Group(args) = tokens.next()? else {
                return None;
            };
            // Commas inside a cfg predicate or attribute arguments are nested groups.
            let mut args = args.stream().into_iter();
            args.find(|token| matches!(token, TokenTree::Punct(p) if p.as_char() == ','))?;
            let mut attribute = TokenStream::new();
            for token in args {
                if matches!(&token, TokenTree::Punct(p) if p.as_char() == ',') {
                    if let Some(line) = forbidden_attribute(std::mem::take(&mut attribute)) {
                        return Some(line);
                    }
                } else {
                    attribute.extend([token]);
                }
            }
            forbidden_attribute(attribute)
        }
        _ => None,
    }
}

fn first_expect(tokens: TokenStream) -> Option<usize> {
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        let group: Group = match token {
            TokenTree::Punct(p) if p.as_char() == '#' => {
                tokens.next_if(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == '!'));
                if let Some(TokenTree::Group(attr)) = tokens.next_if(
                    |t| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Bracket),
                ) && let Some(line) = forbidden_attribute(attr.stream())
                {
                    return Some(line);
                }
                continue;
            }
            TokenTree::Group(group) => group,
            TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => continue,
        };
        if let Some(line) = first_expect(group.stream()) {
            return Some(line);
        }
    }
    None
}

fn main() -> Result<ExitCode, Box<dyn Error>> {
    for path in env::args_os().skip(1) {
        let source = fs::read_to_string(&path)?;
        if let Some(line) = first_expect(source.parse()?) {
            return Err(format!("{}:{line}: #[expect] is forbidden", path.display()).into());
        }
    }
    Ok(ExitCode::SUCCESS)
}
