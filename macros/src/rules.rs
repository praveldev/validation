//! Reads the attributes that stand for rules, and writes their calls.

use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, format_ident, quote_spanned};
use syn::{
    Attribute, Expr, ExprLit, Ident, Lit, LitStr, Meta, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    spanned::Spanned,
};

/// The errors of one macro call, reported together.
#[derive(Default)]
pub struct Errors(pub Vec<syn::Error>);

impl Errors {
    /// Records an error that points at `tokens`.
    pub fn push(&mut self, tokens: impl ToTokens, message: impl std::fmt::Display) {
        self.0.push(syn::Error::new_spanned(tokens, message));
    }
}

/// The rules, which are the methods of `Property`: the name, the smallest and the largest number of values, and what the
/// rule takes, with an example.
const RULES: [(&str, usize, usize, &str); 17] = [
    ("is_not_empty", 0, 0, "no value: `#[is_not_empty]`"),
    ("min_length", 1, 1, "a number: `#[min_length(8)]`"),
    ("max_length", 1, 1, "a number: `#[max_length(100)]`"),
    ("length", 2, 2, "two numbers: `#[length(2, 50)]`"),
    ("is_email", 0, 0, "no value: `#[is_email]`"),
    ("is_url", 0, 0, "no value: `#[is_url]`"),
    ("is_uuid", 0, 0, "no value: `#[is_uuid]`"),
    (
        "matches",
        1,
        1,
        "a pattern in quotes: `#[matches(\"^[a-z]+$\")]`",
    ),
    (
        "is_in",
        1,
        1,
        "a list of texts: `#[is_in([\"red\", \"blue\"])]`",
    ),
    ("min", 1, 1, "a number: `#[min(1)]`"),
    ("max", 1, 1, "a number: `#[max(100)]`"),
    ("is_positive", 0, 0, "no value: `#[is_positive]`"),
    ("array_not_empty", 0, 0, "no value: `#[array_not_empty]`"),
    ("array_min_size", 1, 1, "a number: `#[array_min_size(1)]`"),
    ("array_max_size", 1, 1, "a number: `#[array_max_size(50)]`"),
    (
        "array_unique",
        0,
        1,
        "nothing, or a function that returns the key of an item: `#[array_unique(|item| item.id)]`",
    ),
    (
        "validate_by",
        2,
        2,
        "a function and a message: `#[validate_by(is_even, \"count must be even\")]`",
    ),
];

/// The decorators of `class-validator` for what the type of a field says.
const TYPES: [&str; 7] = [
    "is_string",
    "is_int",
    "is_number",
    "is_boolean",
    "is_array",
    "is_enum",
    "is_optional",
];

/// One argument of a rule.
enum Argument {
    /// `each`.
    Each(Expr),
    /// `message = ".."`, or another name.
    Named(Ident, Expr),
    /// A value.
    Value(Expr),
}

impl Parse for Argument {
    /// Reads `each`, `name = value` or an expression.
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(Ident) && input.peek2(Token![=]) && !input.peek2(Token![==]) {
            let name = input.parse()?;
            input.parse::<Token![=]>()?;
            return Ok(Self::Named(name, input.parse()?));
        }
        let value: Expr = input.parse()?;
        let is_each = matches!(&value, Expr::Path(path) if path.path.is_ident("each"));
        Ok(if is_each {
            Self::Each(value)
        } else {
            Self::Value(value)
        })
    }
}

/// A rule of a field or of the struct.
pub struct Rule {
    name: Ident,
    values: Vec<Expr>,
    /// Whether the rule is for the items of a list.
    pub is_each: bool,
    message: Option<Expr>,
}

/// Whether a field is validated by the rules of its own type.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nested {
    /// When the type has rules.
    Found,
    /// Always. A type without rules is an error.
    Required,
    /// Never.
    Skipped,
}

/// Reads the rules of a field, in the order they are written, and what is said about the rules of its type.
pub fn read_field(attributes: &[Attribute], errors: &mut Errors) -> (Vec<Rule>, Option<Nested>) {
    let (mut rules, mut nested) = (Vec::new(), None);
    for attribute in attributes {
        let path = attribute.path();
        if path.is_ident("is_optional") {
            let message = "write `Option<..>` as the type and remove `#[is_optional]`";
            errors.push(attribute, message);
        } else if let Some(name) = TYPES.iter().find(|name| path.is_ident(name)) {
            let message = format!("the type of the field says this already. Remove `#[{name}]`");
            errors.push(attribute, message);
        } else if path.is_ident("validate_nested") {
            if nested.replace(read_nested(attribute, errors)).is_some() {
                errors.push(attribute, "`#[validate_nested]` is given twice");
            }
        } else {
            rules.extend(read_rule(attribute, errors));
        }
    }
    (rules, nested)
}

/// Reads the rules of the struct, which are all `#[validate_by]`. Any other rule is reported.
pub fn read_struct(attributes: &[Attribute], errors: &mut Errors) -> Vec<Rule> {
    let is_own = |attribute: &&Attribute| attribute.path().is_ident("validate_by");
    for attribute in attributes.iter().filter(|one| !is_own(one)) {
        reject_rule(attribute, errors);
    }
    let own = attributes.iter().filter(is_own);
    let rules: Vec<_> = own.filter_map(|one| read_rule(one, errors)).collect();
    for rule in rules.iter().filter(|rule| rule.is_each) {
        errors.push(&rule.name, "a struct has no items. Remove `each`");
    }
    rules
}

/// Reports a rule of a field that is written on the struct. rustc would ignore it without a word.
fn reject_rule(attribute: &Attribute, errors: &mut Errors) {
    let names = RULES.iter().map(|(name, ..)| name).chain(&TYPES);
    let mut names = names.chain(&["validate_nested"]);
    if let Some(name) = names.find(|name| attribute.path().is_ident(name)) {
        let message = format!("`#[{name}]` is a rule for a field. Put it on one");
        errors.push(attribute, message);
    }
}

/// Reads `#[validate_nested]`. Anything but `skip` between the parentheses is reported.
fn read_nested(attribute: &Attribute, errors: &mut Errors) -> Nested {
    if matches!(attribute.meta, Meta::Path(_)) {
        return Nested::Required;
    }
    if !attribute
        .parse_args::<Ident>()
        .is_ok_and(|word| word == "skip")
    {
        let message = "`#[validate_nested]` takes nothing or `skip`. The items of a list are validated without `each`";
        errors.push(attribute, message);
    }
    Nested::Skipped
}

/// Reads one rule. Returns `None` for another attribute, and after reporting what is wrong with the arguments.
fn read_rule(attribute: &Attribute, errors: &mut Errors) -> Option<Rule> {
    let name = attribute.path().get_ident()?;
    let (_, least, most, usage) = RULES.iter().find(|(rule, ..)| name == rule)?;
    let usage = format!("`#[{name}]` takes {usage}");
    let known = errors.0.len();
    let parser = Punctuated::<Argument, Token![,]>::parse_terminated;
    let arguments = match &attribute.meta {
        Meta::Path(_) => Punctuated::new(),
        Meta::List(list) => match list.parse_args_with(parser) {
            Ok(arguments) => arguments,
            Err(error) => {
                errors.0.push(syn::Error::new(error.span(), usage));
                return None;
            }
        },
        Meta::NameValue(_) => {
            errors.push(attribute, usage);
            return None;
        }
    };
    let mut rule = Rule {
        name: name.clone(),
        values: Vec::new(),
        is_each: false,
        message: None,
    };
    for argument in arguments {
        match argument {
            Argument::Each(word) if rule.is_each => errors.push(word, "`each` is given twice"),
            Argument::Each(_) => rule.is_each = true,
            Argument::Named(word, _) if word != "message" => {
                let message = format!(
                    "a rule has no option `{word}`. Besides its values, it takes `each` and `message = \"..\"`"
                );
                errors.push(word, message);
            }
            Argument::Named(word, _) if name == "validate_by" => {
                errors.push(word, "the message is the second value. Remove `message =`");
            }
            Argument::Named(word, _) if rule.message.is_some() => {
                errors.push(word, "`message` is given twice");
            }
            Argument::Named(_, text) => rule.message = Some(text),
            Argument::Value(value) if rule.values.len() == *most => errors.push(value, &usage),
            Argument::Value(value) => rule.values.push(value),
        }
    }
    if errors.0.len() == known {
        if rule.values.len() < *least {
            errors.push(attribute, usage);
        } else if name == "matches" {
            rule.check_pattern(&usage, errors);
        }
    }
    (errors.0.len() == known).then_some(rule)
}

/// Returns the text of a string literal, also of one that comes from an argument of `macro_rules!`.
fn text(value: &Expr) -> Option<&LitStr> {
    match value {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Some(text),
        Expr::Group(group) => text(&group.expr),
        _ => None,
    }
}

impl Rule {
    /// Tells whether the rule is a function of the application.
    pub fn is_function(&self) -> bool {
        self.name == "validate_by"
    }

    /// Returns the pattern of `#[matches]`.
    fn pattern(&self) -> Option<&LitStr> {
        self.values
            .first()
            .filter(|_| self.name == "matches")
            .and_then(text)
    }

    /// Reports a pattern that is not a literal, or that is no regular expression.
    fn check_pattern(&self, usage: &str, errors: &mut Errors) {
        let Some(pattern) = self.pattern() else {
            errors.push(self.values.first(), usage);
            return;
        };
        let reason = match regex_syntax::parse(&pattern.value()) {
            Ok(_) => return,
            Err(regex_syntax::Error::Parse(error)) => error.kind().to_string(),
            Err(regex_syntax::Error::Translate(error)) => error.kind().to_string(),
            Err(error) => error.to_string(),
        };
        errors.push(
            pattern,
            format!("this is not a valid regular expression: {reason}"),
        );
    }

    /// Writes the calls on a `Property`: the rule, and its message. The pattern of a `#[matches]` is added to
    /// `patterns`, as a `static` that the call refers to. The calls point at `target`, which is the type of the field,
    /// so that an error of rustc about that type does too. The values keep their own place.
    pub fn expand(&self, patterns: &mut Vec<TokenStream>, target: Span) -> TokenStream {
        let (name, values) = (&self.name, &self.values);
        let mut method = name.clone();
        method.set_span(target);
        let call = if let Some(pattern) = self.pattern() {
            let span = Span::mixed_site().located_at(pattern.span());
            let constant = format_ident!("__PRAVEL_PATTERN_{}", patterns.len() + 1, span = span);
            patterns.push(quote_spanned! {span=>
                static #constant: ::pravel_validation::Pattern = ::pravel_validation::Pattern::new(#pattern);
            });
            quote_spanned!(target=> #method(&#constant))
        } else if name == "is_in" {
            let lists = values
                .iter()
                .map(|list| quote_spanned!(Span::call_site().located_at(list.span())=> &#list));
            quote_spanned!(target=> #method(#(#lists),*))
        } else if name == "array_unique" && !values.is_empty() {
            let by_key = Ident::new("array_unique_by", target);
            quote_spanned!(target=> #by_key(#(#values),*))
        } else {
            quote_spanned!(target=> #method(#(#values),*))
        };
        let message = self.message.iter();
        quote_spanned!(target=> .#call #(.message(#message))*)
    }
}
