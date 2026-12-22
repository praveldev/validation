//! `#[derive(Validate)]`: reads a struct and writes `impl Validate`.

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::{Data, DeriveInput, Field, Fields, Ident, LitStr, Type, spanned::Spanned};

use crate::{
    rules::{Errors, Nested, Rule, read_field, read_struct},
    serde_names::Names,
};

/// A field and its rules.
struct Property {
    field: Ident,
    /// The name in the JSON, or nothing for a flattened field.
    name: String,
    ty: Type,
    rules: Vec<Rule>,
    nested: Nested,
}

/// Expands `#[derive(Validate)]`.
pub fn expand(item: TokenStream) -> TokenStream {
    let input = match syn::parse2::<DeriveInput>(item) {
        Ok(input) => input,
        Err(error) => return error.to_compile_error(),
    };
    let mut errors = Errors::default();
    let mut body = read_body(&input, &mut errors);
    if !errors.0.is_empty() {
        // Stands in for the rules, so that rustc does not also say that the type has none.
        body = quote!(::std::vec::Vec::new());
    }
    let class = &input.ident;
    let (parameters, arguments, conditions) = input.generics.split_for_impl();
    let errors = errors.0.iter().map(syn::Error::to_compile_error);
    quote! {
        #[automatically_derived]
        impl #parameters ::pravel_validation::Validate for #class #arguments #conditions {
            /// Checks the rules of every field, then those of the struct. Returns the messages of the broken ones.
            #[allow(deprecated, unused_mut)]
            fn validate(&self) -> ::std::vec::Vec<::std::string::String> {
                #body
            }
        }
        #(#errors)*
    }
}

/// Reads the rules of a struct and writes the body of `validate`. An item of another shape is reported.
fn read_body(input: &DeriveInput, errors: &mut Errors) -> TokenStream {
    let Data::Struct(syn::DataStruct {
        fields: Fields::Named(fields),
        ..
    }) = &input.data
    else {
        let message = "`Validate` is derived for a struct with named fields. For this type, implement \
                       `pravel::Validate` by hand";
        errors.push(&input.ident, message);
        return TokenStream::new();
    };
    let own_rules = read_struct(&input.attrs, errors);
    let names = Names::read(&input.attrs);
    let mut patterns = Vec::new();
    let mut checks = TokenStream::new();
    for field in &fields.named {
        if let Some(property) = read(field, &names, input, errors) {
            checks.extend(property.expand_rules(&mut patterns));
            checks.extend(property.expand_nested());
        }
    }
    if !own_rules.is_empty() {
        let calls = own_rules
            .iter()
            .rev()
            .map(|rule| rule.expand(&mut patterns, Span::call_site()));
        checks.extend(quote!(__pravel_rules.property("", self) #(#calls)*;));
    }
    quote! {
        #[allow(unused_imports)]
        use ::pravel_validation::__private::{DetectNested as _, DetectNumbered as _, NotOptional as _, SkipNested as _};
        #(#patterns)*
        let mut __pravel_rules = ::pravel_validation::Rules::new();
        #checks
        __pravel_rules.finish()
    }
}

/// Reads a field. One whose type has a parameter needs a decision about nested rules, and is reported without it.
fn read(
    field: &Field,
    names: &Names,
    input: &DeriveInput,
    errors: &mut Errors,
) -> Option<Property> {
    let name = field.ident.clone()?;
    let (rules, nested) = read_field(&field.attrs, errors);
    if nested.is_none()
        && !is_marker(&field.ty)
        && let Some(parameter) = find_parameter(field.ty.to_token_stream(), input)
    {
        let message = format!(
            "pravel cannot tell whether `{parameter}` has rules. Add `#[validate_nested]` and `{parameter}: \
             Validate`, or `#[validate_nested(skip)]`"
        );
        errors.push(&field.ty, message);
    }
    Some(Property {
        name: Names::read(&field.attrs).of_field(&name, names),
        field: name,
        ty: field.ty.clone(),
        rules,
        nested: nested.unwrap_or(Nested::Found),
    })
}

/// Tells whether a type is a `PhantomData`, which has no value to validate.
fn is_marker(ty: &Type) -> bool {
    matches!(ty, Type::Path(path)
        if path.path.segments.last().is_some_and(|last| last.ident == "PhantomData"))
}

/// Returns the first type or const parameter of the struct that `tokens` name. Before the parameter is known, the
/// compiler cannot find out whether such a type has rules, and would take it for one without.
fn find_parameter(tokens: TokenStream, input: &DeriveInput) -> Option<Ident> {
    tokens.into_iter().find_map(|token| match token {
        TokenTree::Group(group) => find_parameter(group.stream(), input),
        TokenTree::Ident(word) => {
            let types = input.generics.type_params().map(|one| &one.ident);
            let constants = input.generics.const_params().map(|one| &one.ident);
            let is_parameter = types.chain(constants).any(|one| *one == word);
            is_parameter.then_some(word)
        }
        _ => None,
    })
}

impl Property {
    /// Writes the rules of the field, from the bottom one to the top one. Neighbours that are all for the value, or all
    /// for its items, share a statement.
    fn expand_rules(&self, patterns: &mut Vec<TokenStream>) -> TokenStream {
        let (field, name) = (&self.field, &self.name);
        let rules: Vec<_> = self.rules.iter().rev().collect();
        // An error about the type of the field points at it.
        let span = Span::call_site().located_at(self.ty.span());
        let mut member = field.clone();
        member.set_span(span);
        let value = quote_spanned!(span=> &self.#member);
        let key = LitStr::new(name, span);
        let target = Ident::new("__pravel_rules", span);
        let mut statements = TokenStream::new();
        for group in rules.chunk_by(|one, next| one.is_each == next.is_each) {
            let is_each = group.first().is_some_and(|rule| rule.is_each);
            let start = Ident::new(if is_each { "each" } else { "property" }, span);
            let calls = group.iter().map(|rule| rule.expand(patterns, span));
            // Only the function of the application would be asked about `None`.
            let has_function = group.iter().any(|rule| rule.is_function());
            let optional = has_function.then(|| quote_spanned!(span=> .is_optional()));
            let receiver = quote_spanned!(span=> #target.#start(#key, #value) #optional);
            statements.extend(quote!(#receiver #(#calls)*;));
        }
        statements
    }

    /// Writes the validation of the value by the rules of its own type.
    fn expand_nested(&self) -> TokenStream {
        let (field, name, ty) = (&self.field, &self.name, &self.ty);
        let span = Span::call_site().located_at(ty.span());
        match self.nested {
            Nested::Skipped => TokenStream::new(),
            Nested::Required => quote_spanned! {span=>
                __pravel_rules.nested::<#ty>(#name, &self.#field);
            },
            Nested::Found => quote_spanned! {span=>
                (&&&::pravel_validation::__private::NestedProbe(&self.#field))
                    .__pravel_nested(&mut __pravel_rules, #name);
            },
        }
    }
}
